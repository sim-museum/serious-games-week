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

#define F_GRAFIX
	 
#include	"DOSDEFS.H"
#include	"WORLDINC.H"

#include	"PLANETYP.H"
#include	"MYANGLES.H"
#include	"ENUMBITS.M"
#include	"FLYMODEL.H"
BITABLE		(Bool);
#include	"MYMATH.H"
#include	"MILES.H"
#include	"MISSMAN2.H"
#include	"RANGES.H"
#include	"SPEED.H"
#include	"MYTIME.H"
#include	"3DCOM.H"
#include	"LANDSCAP.H"
#include	"VIEWSEL.H"
#include	"AI.H"
#include	"FLYINIT.H"
#include	"SAVEGAME.H"
#include	"COLLIDED.H"
#if BOB_LINUX
extern "C" int bob_accel_fix_on();
#endif
#include	"TRANSITE.H"
#include	"CONTLIST.H"
#include	"PERSONS2.H"
#include	"WINMOVE.H"
#include	"MONOTXT.H"
#include	"MODVEC.H"
#include	"MODEL.H"
#include	"GLOBREFS.H"
#include	"AREATYPE.H"
#include	"3DCODE.H"
#include	"SHAPES.H"
#include	"MOVEMENT.H"
#include	"REPLAY.H"
#include	"NODE.H"
#include	"OVERLAY.H"
#include	"RCHATTER.H"
#include	"../MFC/RESOURCE.H"
#include	"AIRSTRUC.H"
#include	"ANIMMOVE.H"
#include	"FASTMATH.H"
#include	"IMPACT.H"
#include	"GRID.H"
#if defined(BOB_LINUX)
#include	"bob_airfield_ground.h"
#endif

extern DPlay _DPlay;

#define TRACEMOVE

UWord AirStruc::airdensityratiosquareroot[] =
			{
				65535,
				64383,
				63357,
				62280,
				61387,
				60377,
				59282,
				58236,
				57172,
				56233,
				55203,
				54230,
				53239,
				52230,
				51200,
				50231,
				49243,
				48149,
				46943,
				45705,
				44525,
				43218,
				42162,
				41080
	};


static RequiredBankDataElement 	RequiredBankData[] =
			{
				{ANGLES_0Deg, ANGLES_0Deg},
				{ANGLES_ThirdDeg, ANGLES_2_5Deg},
				{ANGLES_1Deg, ANGLES_20Deg},
				{ANGLES_5Deg, ANGLES_35Deg},
				{ANGLES_30Deg, MAXROLL},
				{ANGLES_180BareDeg, MAXROLL}
			};

UWord AirStruc::vel_to_aoa[] =

			{
				ANGLES_40Deg,
				ANGLES_34Deg,
				ANGLES_25Deg,
				ANGLES_18Deg,
				ANGLES_10Deg,
				ANGLES_6Deg,
				ANGLES_4Deg,
				ANGLES_3Deg,
				ANGLES_2_5Deg,
				ANGLES_2Deg,
				ANGLES_1_67Deg,
				ANGLES_1_33Deg,
				ANGLES_1Deg,
				ANGLES_0Deg,
				ANGLES_0Deg,
				ANGLES_0Deg,
				ANGLES_0Deg,
				ANGLES_0Deg,
				ANGLES_0Deg

			};
SLong const 	MAXALTITUDE_CM 	=	2200000;
SLong const 	WORD_FRACT   	=	65536;

COORDS3D* AirStruc::PositionWRTLeader (AirStrucPtr lf)

{
 	SLong	x,y,z;

	if (formpos==0)
	{
		assert	(fly.leadflight && "Moving main leader wrt self!");
		GetEscort_xyz (formation);
	}
	else
	if (formpos&InWingMAX)	
	{	
		GetFollower_xyz ( formation, lf);
	}
	else
	if (formpos&InFormMAX)	
	{
		GetFlightLeader_xyz (formation,lf);
	}
	return (&despos);	
}

#if defined(BOB_LINUX)
static COORDS3D* afg_takeoff_pos(AirStruc* me, AirStrucPtr leader)
{
	const int pt = me->classtype->planetext;
	const SLong lat = bob_afg_lat_cm(pt), row = bob_afg_row_cm(pt);
	const int k = me->formpos & InFormMAX, w = me->formpos & InWingMAX;
	AirStrucPtr ref; SLong dright = 0, dback = 0;
	if (me->formpos == 0)
	{
		ref = me->fly.leadflight;
		Float s, c; Math_Lib.high_sin_cos(ref->hdg, s, c);
		SLong edge = bob_afg_span_cm(ref->classtype->planetext) / 2;
		for (AirStrucPtr a = AirStrucPtr(mobileitem::GetACList()); a; a = AirStrucPtr(a->nextmobile))
		{
			if (a == me || (a->movecode != AUTO_TAKEOFF && a->movecode != AUTO_TRAININGTAKEOFF && a->vel_ != 0)) continue;
			Float dx = Float(a->World.X - ref->World.X), dz = Float(a->World.Z - ref->World.Z);
			if (dx * dx + dz * dz > Float(300000) * Float(300000)) continue;
			SLong r = SLong(dx * c - dz * s) + bob_afg_span_cm(a->classtype->planetext) / 2;
			if (r > edge) edge = r;
		}
		dright = edge + 1500 + bob_afg_span_cm(pt) / 2;
	}
	else if (w)
	{
		if (leader == NULL)
		{
			leader = *me->leader;
			if (!leader)
				leader = AirStrucPtr(*me)->fly.leadelt();
		}
		ref = leader;
		dright = SLong(w - (ref->formpos & InWingMAX)) * lat;
	}
	else
	{
		ref = leader ? leader : me->fly.leadflight;
		dback = SLong(k - (ref->formpos & InFormMAX)) * row;
	}
	Float s, c; Math_Lib.high_sin_cos(ref->hdg, s, c);
	me->despos.X = ref->World.X + SLong(Float(dright) * c - Float(dback) * s);
	me->despos.Y = ref->World.Y;
	me->despos.Z = ref->World.Z + SLong(-Float(dright) * s - Float(dback) * c);
	return &me->despos;
}
#endif

COORDS3D* AirStruc::PositionTakeOffWRTLeader (AirStrucPtr leader)
{
 	SLong	x,y,z;
#if defined(BOB_LINUX)
	if (bob_afg_on())
		return afg_takeoff_pos(this, leader);
#endif

	if (formpos==0)
	{
		assert	(fly.leadflight && "Moving main leader wrt leader!");
		despos = fly.leadflight->World;
		despos.X +=1000;
	}
	else
	if (formpos&InWingMAX)	
	{	
		if(leader == NULL)
		{
			leader=*this->leader;
			if (!leader)
				leader=AirStrucPtr(*this)->fly.leadelt();
		}
		int formationpos = (formpos&InWingMAX) - 1;
		if (leader->follower==this && formationpos>0)
		{
			formationpos=formationpos/2+TakeOff_FormationWing.formationtype.numentries-1;
		}
		Formation_xyz(leader->hdg,&TakeOff_FormationWing.formationtype,formationpos);
	}
	else
	if (formpos&InFormMAX)	
	{
		if (leader==NULL)
			leader=fly.leadflight;
		Formation_xyz(leader->hdg,&TakeOff_FormationSquad.formationtype,(formpos&InFormMAX)-1);
	}
	despos += leader->World;
	return (&despos);	

}
Bool	AirStruc::CopyLeaderSub (AirStrucPtr lf)
{

	SWord deltahdg = SWord(lf->hdg) - SWord(hdg);
	if((deltahdg > ANGLES_5Deg) || (-deltahdg > ANGLES_5Deg))
	{
		information = IF_OUT_POS;
		return(TRUE);
	}
	SWord deltapitch = SWord(lf->pitch) - SWord(pitch);
	if((deltapitch > ANGLES_5Deg) || (-deltapitch > ANGLES_5Deg))
	{
		information = IF_OUT_POS;
		return(TRUE);
	}

	assert(lf&&"No leader in copy");
	pitch 	= lf->pitch;
	hdg 	= lf->hdg;
	roll 	= lf->roll;
	fly.cpitch 	= lf->fly.cpitch;	

	vel_x =lf->vel_x;						
	vel_y =lf->vel_y;						
	vel_z =lf->vel_z;						
	vel_ 	=lf->vel_;

	if((this != Persons2::PlayerSeenAC) && (this != Persons2::PlayerGhostAC))
	{
		fly.rudder = lf->fly.rudder;
		fly.aileron = lf->fly.aileron;
		fly.elevator = lf->fly.elevator;
	}

	if (roll==ANGLES_0Deg)
		return TRUE;
	else
		return FALSE;
}

void AirStruc::CopyLeader (AirStrucPtr lf)
{
	if (CopyLeaderSub (lf))
	{
		NewPosition();
		if(leader)
		{
			fly.pModel->FrameCount--;
			World.Y -= CalcWobbleDY();
			fly.pModel->FrameCount++;
		}
	}
	else
	{
		COORDS3D desworld = *PositionWRTLeader (lf);
	 	FP dist2 = Distance3DSquared(&desworld);
		if(dist2 > FP(1000) * FP(1000))
		{
			information = IF_OUT_POS;
			NewPosition();
		}
		else
			World = desworld;
	}

	if(leader)
		World.Y += CalcWobbleDY();

		
	SetFlightParams ();
	uniqueID.changed = TRUE;
}

SWord AirStruc::CalcWobbleDY()
{
	if(this == Persons2::PlayerGhostAC)
		return(0);

	SWord time =  1024 * uniqueID.count;
	time       += 16 * TimerCode::FRAMETIME * fly.pModel->FrameCount ;
	time       =  Math_Lib.K8sin128(time);
	return(time);
}

SWord AirStruc::CalcWobbleVY()
{
	if(this == Persons2::PlayerGhostAC)
		return(0);

	SWord time =  1024 * uniqueID.count;
	time       += 16 * TimerCode::FRAMETIME * fly.pModel->FrameCount;
	time	   = Math_Lib.K8cos(time)>>1;
	return(time);
}

void	AirStruc::AutoToGrndPitchRoll(ANGLES grndroll,ANGLES grndpitch)
{
	if (((UWord) fly.cpitch) > ANGLES_180Deg)
		fly.cpitch = grndpitch;

	if (((UWord) pitch) > ANGLES_180Deg)
	{
		pitch = grndpitch;
	}
	else
	{
		if (((UWord) pitch) > (classtype->deckangle + grndpitch))
			pitch = classtype->deckangle+ grndpitch;
		else
			pitch = grndpitch;
	}

	if ((roll- grndroll) > 0)
		roll -= (Angles)Timer_Code.FRAMETIME;
	else
		roll += (Angles)Timer_Code.FRAMETIME;
}

void	MoveAirStruc::AutoDeathSequence()
{
	SLong	groundheight = Trans_Obj.GetGroundLevel(*this);
	if (World.Y <= groundheight)
	{
		World.Y = groundheight;
		Trans_Obj.LandedEffect(*this,_Collide.NOSE_TOUCH);
	}
	else
	{
		mobileitem* mob = MobileItemPtr(this);
		Trans_Obj.MobileMoveDeadAC(mob);
	}
	SetFlightParams ();
	UpdateDeathTime(DEADTIMEOUT_NORM,true);

	if (this == Persons2::PlayerSeenAC)
	{
		EngineInfo	left_engine;

		left_engine.rpm_starter = 0;
		left_engine.rattle = 0;			
		left_engine.cockpitnobble = 0;
		left_engine.rpm_engine = fly.rpm;
		left_engine.velocity = vel_;

 		OverLay.SetInfoLineVals(SLong(float(vel_) * 0.001), 0, SLong(float(World.Y) * (3.2808 / 100.)), hdg / 182, fly.thrustpercent);

		_Miles.PlayEngine(this,left_engine,left_engine);
	}
}

void	MoveAirStruc::AutoDeathGlide()
{
	SLong groundheight = Trans_Obj.GetGroundLevel(*this);	

	PitchIntercept = ANGLES_350Deg;
	AutoCalcPitch();
	
	SWord reqroll = 0;
	if(ai.homebase)
	{
		InterceptandRange(ai.homebase);
		SWord reqdeltahdg = hdg - HdgIntercept;
 		reqroll = FindRequiredRoll(reqdeltahdg, RequiredBankData);
		SimpleMoveToRoll(reqroll);
	}

	if(World.Y <= groundheight)
	{														
		World.Y = groundheight;								
		if(!fly.numinsag)
			Trans_Obj.LandedEffect(*this,_Collide.NOSE_TOUCH);	
		else
		{
			Trans_Obj.LaunchBigExplosion(this, *currworld, shape);
			DestroySag();
		}

		return;
	}

	hdg += CalcHdg();
	CalcVelAlt();
	CalcXYZVel();
	NewPosition();
	SetFlightParams ();
	if(!fly.numinsag)
		UpdateDeathTime(DEADTIMEOUT_NORM);
}

void	MoveAirStruc::AutoResurrect (AirStrucPtr ac)
{
	Bool Owner;
	ULong n;
	ULong MaxHeight;

	if (ac == Manual_Pilot.ControlledAC2)
	{
		if (_DPlay.FirstResurrectFrame)
		{

			if (ac->fly.pModel->GroundHeight>ac->World.Y)
				ac->World.Y=ac->fly.pModel->GroundHeight+FT_10;

			_DPlay.RepairAircraft (ac);
			_DPlay.AllowSuicide=FALSE;

			Manual_Pilot.controlmode=ManualPilot::PILOTDEAD;

			Manual_Pilot.ControlledAC2->roll = ANGLES_0Deg;
			Manual_Pilot.ControlledAC2->pitch = ANGLES_0Deg;

			Manual_Pilot.ControlledAC2->vel_=0;
		
			_DPlay.FirstResurrectFrame=false;
		}

		ac->World.Y+=FT_10;
	
		ac->hdg += ANGLES_4Deg;

		Persons2::PlayerSeenAC->fly.pModel->UpdateModel(Persons2::PlayerSeenAC);

		MaxHeight = 0;
		for (n=0; n<MAXPLAYERS; n++)
		{
			if (_DPlay.ActivePlayers&(1<<n))
			{
				AirStrucPtr ac2;
				ac2 = (AirStrucPtr)MobileItem::currworld->ConvertPtrUID ((UniqueID)_DPlay.AllocPacket [n]);
				if (ac2)
				{
					if (ac != ac2)
					{
						if (ac2->World.Y > MaxHeight)
							MaxHeight = ac2->World.Y;
					}
				}
			}
		}

		if (MaxHeight == 0)
			MaxHeight=FT_10000;

		MaxHeight += FT_2000;

		if (MaxHeight > FT_10000)
			MaxHeight = FT_10000;

 		if (Key_Tests.KeyPress3d(RESURRECTKEY) || (ac->World.Y >= MaxHeight))
		{

			if (ac->fly.pModel->EngineList)
			{
				if (ac->fly.pModel->EngineList->Type==ET_JET)
				{

					Manual_Pilot.ControlledAC2->vel_ = (MPH400+MPH100);
				}
				else
				{

					Manual_Pilot.ControlledAC2->vel_ = (MPH200+MPH100);
				}
			}
			else
			{
				
				Manual_Pilot.ControlledAC2->vel_=0;
			}

			_DPlay.FirstResurrectFrame=true;

			ac->Status.deaded=FALSE;
			Persons2::PlayerSeenAC->fly.pModel->UpdateModel(Persons2::PlayerSeenAC);
			ac->movecode = AUTO_FOLLOWWP;
			ac->information = IF_OUT_POS;
			Manual_Pilot.controlmode=ManualPilot::MANUAL;
			for(int i = 0; i < 4; i++)
				ac->fly.fuel_content[i] = ac->classtype->fueltankcap[i]*1000;

			_DPlay.RepairAircraft(ac);
			_DPlay.ResetCommsSurfaces();

			if (ac->fly.pModel)
			{
				ac->fly.pModel->EmergencyGearUsed = FALSE;
				PAERODEVICE pAeroDevice;
				for(pAeroDevice = ac->fly.pModel->DeviceList; pAeroDevice; pAeroDevice = pAeroDevice->List.NextItem())
				{
					{
						pAeroDevice->Broken = FALSE;
					}
				}
			}

			_DPlay.NewSpecial(DPlay::PIDC_RESURRECTEND);
			Persons2::PlayerSeenAC->ai.radiosilent=FALSE;
			Persons2::PlayerGhostAC->ai.radiosilent=FALSE;
			_Miles.ResetSoundFlags();
			_DPlay.viewtime=true;
			_DPlay.AllowSuicide=TRUE;
			_DPlay.SuicideTime=0;
			_DPlay.resurrectend=true;
			Trans_Obj.View_Object->SetToPiloted((itemptr)Persons2::PlayerSeenAC,false);
		}
	}
	else
	{

		_DPlay.RepairAircraft (ac);
	}
}

void MoveAirStruc::AutoFollowWpWing (AirStrucPtr MyLeader)
{
	const int CanSideSlip = 1;
	const int InFront     = 2;
	const int Beside      = 3;
	const int Behind      = 4;
	char  RelPos = 0;

	AirStrucPtr lf;
	if(MyLeader)  
		lf = MyLeader;
	else
		lf = FindLeadCandidate();

	SWord MaxRoll = ANGLES_60Deg;
	SWord MaxPitch = ANGLES_15Deg;
	SWord leadroll = SWord(lf->roll);		if(leadroll < 0)	leadroll *= -1;
	SWord leadpitch = SWord(lf->pitch);		if(leadpitch < 0)	leadpitch *= -1;

	if((!formpos) && (Distance3DSquared(&lf->World) > FP(15000) * FP(15000)))
		MaxRoll = ANGLES_15Deg;
					 	
	if(	((leadroll > MaxRoll) || (leadpitch > MaxPitch) || (lf->vel_ < lf->classtype->minvel))
		&& ((!currworld->vp) || (!currworld->vp->Accel()))	)
		information = IF_OUT_POS;

	if(World.Y < fly.pModel->GroundHeight + 5000)
		information = IF_OUT_POS;

	if(!(fly.pModel->FrameCount & 0xff))
		information = IF_OUT_POS;

	if(information == IF_IN_POS)	
	{
		if (slowdownleader)
		{
			Bool DontSlowDown = FALSE;
			if(	   ((lf->classtype->visible == JU88) || (lf->classtype->visible == HE11) || (lf->classtype->visible == DO17))
				&& ((classtype->visible != JU88) && (classtype->visible != HE11) && (classtype->visible != DO17)) )
				DontSlowDown = TRUE;
			
			if(!DontSlowDown)
				lf->slowdownleader=TRUE;
		}

		slowdownleader=FALSE;
		CopyLeader (lf);
	}
	else
	{
		if(!TimeLeft())
		{
			Bool GotIntoFormation = FALSE;
			Bool DontSlowDown = FALSE;
			if((lf->classtype->aerobaticfactor == AEROBATIC_LOW) && (classtype->aerobaticfactor != AEROBATIC_LOW))
				DontSlowDown = TRUE;
			

			despos = *PositionWRTLeader(lf);
#ifndef NDEBUG
if(despos.Y > lf->World.Y + 100000)
	INT3;
#endif
			if((leader) && (Distance3DSquared(&despos) < FP(1000) * FP(1000)))
				despos.Y += CalcWobbleDY();

			despos.X -= (lf->vel_x * Timer_Code.FRAMETIME) / 10000;
			despos.Y -= (lf->vel_y * Timer_Code.FRAMETIME) / 10000;
			despos.Z -= (lf->vel_z * Timer_Code.FRAMETIME) / 10000;

			if((World.Y < HIGHESTGROUND) && (World.Y < fly.pModel->GroundHeight + 5000))
				despos.Y += 10000;

			COORDS3D GlobDelta, LocalDelta;
			GlobDelta.X = despos.X - World.X;
			GlobDelta.Y = despos.Y - World.Y;
			GlobDelta.Z = despos.Z - World.Z;
			RotateToHdg(GlobDelta, LocalDelta, lf->hdg);
			
			COORDS3D AbsD;
			AbsD.X = LocalDelta.X;	if(AbsD.X < 0) AbsD.X *= -1;
			AbsD.Y = LocalDelta.Y;	if(AbsD.Y < 0) AbsD.Y *= -1;
			AbsD.Z = LocalDelta.Z;	if(AbsD.Z < 0) AbsD.Z *= -1;

			FP RangeSq = Distance3DSquared(&despos);
			if(RangeSq > FP(METRES100 * METRES100))
				Status.Drawn=FALSE;			

			if(RangeSq < FP(METRES50) * FP(METRES50))
				information = IF_NEAR_POS;
			else
				information = IF_OUT_POS;
			
			if(		(information >= IF_NEAR_POS)
				&&	(vel_ > classtype->minvel)
				&&	((lf->hdg - hdg < ANGLES_5Deg) && (hdg - lf->hdg < ANGLES_5Deg)) 
				&&	((lf->roll <= ANGLES_60Deg) && (-lf->roll <= ANGLES_60Deg)) )
				RelPos = CanSideSlip;
			else
			{
				if(AbsD.X > AbsD.Z)			RelPos = Beside;
				else
				{
					if(LocalDelta.Z > 0)	RelPos = Behind;
					else					RelPos = InFront;
				}
			}

			if(RelPos == CanSideSlip)
			{
				Range = Distance3D(&despos);
				CalcVelWing(lf, LocalDelta.Z);
				GotIntoFormation = SideSlip (lf);

				if(	(!currworld->vp) ||	(currworld->vp->Accel()) )
					GotIntoFormation = TRUE;
			}
			else
			{
				Bool level = TRUE;
				FP leadtime = 0;

				COORDS3D GlobVel;
				COORDS3D LocalVel;
				GlobVel.X = vel_x;
				GlobVel.Y = vel_y;
				GlobVel.Z = vel_z;
				RotateToHdg(GlobVel, LocalVel, lf->hdg);
				
				switch(RelPos)
				{
					case Behind:
					{
						if(LocalVel.Z > lf->vel_)
							leadtime = (FP(LocalDelta.Z) * 20000.0) / FP(LocalVel.Z - lf->vel_);
						else leadtime = 60 * SECS100;
						level &= CalcVelWing(lf, LocalDelta.Z);
						break;
					}
				
					case Beside:
					{
						if(FP(LocalDelta.X) * FP(LocalVel.X) > 0)
						{
							leadtime = (FP(LocalDelta.X) * 20000.0) / LocalVel.X;
							FP maxtime = FP(LocalDelta.X) / 10.0;
							if(maxtime < 0) maxtime *= -1;
							if(leadtime > maxtime)
								leadtime = maxtime;
						}
						level &= CalcVelWing(lf, LocalDelta.Z);

						DontSlowDown = TRUE;
						break;
					}
				
					case InFront:
					{
						if(LocalDelta.Z < -50000)
							level &= CalcVelWing(lf, 100000);
						else
						{
							level &= CalcVelWing(lf, LocalDelta.Z);
							if(LocalVel.Z < lf->vel_)
								leadtime = (FP(LocalDelta.Z) * 20000.0) / FP(LocalVel.Z - lf->vel_);
							else
								leadtime = 20*SECS100;
						}
						
						DontSlowDown = TRUE;
						break;
					}
					break;

				}			

				COORDS3D AimPos = despos;
				if(lf->vel_ < lf->classtype->landingspeed) 
					AimPos.Y += FT_1000;
			
				int mintime = 256;
				if(classtype->aerobaticfactor == AEROBATIC_LOW)
					mintime = 1024;
				if(leadtime < mintime)
					leadtime = mintime;
				
				if(leadtime > 0)
				{
					MODMAXMIN(leadtime, 0, 30*SECS100);

					AimPos.X += (leadtime * FP(lf->vel_x)) / 10000.0;
					AimPos.Y += (leadtime * FP(lf->vel_y)) / 10000.0;
					if(AimPos.Y < fly.pModel->GroundHeight)
						AimPos.Y = (AimPos.Y + fly.pModel->GroundHeight) / 2;
					AimPos.Z += (leadtime * FP(lf->vel_z)) / 10000.0;
				}
				InterceptandRange(&AimPos);
				level &= AutoCalcPitch();
				SWord desroll = FindRequiredRoll(hdg - HdgIntercept, RequiredBankData);
				SimpleMoveToRoll(desroll);
				hdg += CalcHdg();
				
				CalcXYZVel ();

				if((level) && (SWord(roll) == 0) && (hdg == HdgIntercept))
				{
					if(RangeSq > FP(KM10) * FP(KM10))
						SetManoeuvreTime(THIRTYSECS100);
					else if(RangeSq > FP(KM1) * FP(KM1))
						SetManoeuvreTime(FIVESECS100);
				}
			}
			if(GotIntoFormation)
			{
				information = IF_IN_POS;				
				World=despos;
			}

			if(!DontSlowDown)
				lf->slowdownleader = TRUE;

			slowdownleader=FALSE;
		}
		NewPosition ();
		SetFlightParams ();
	}
}		
		
AirStrucPtr	AirStruc::FlyEscortTo()
{

	AirStrucPtr candidate=NULL;
	candidate = FindLeadCandidate();

	if((candidate) && (Distance3DSquared(&candidate->World) < FP(5000000) * FP(5000000)))
		if (candidate->waypoint==waypoint)
		{
			if (movecode==AUTO_TELLLEADER)
				return candidate;
			if ((candidate->movecode&-2)==AUTOSAG_TRACKEXPFOLLOW)
				if (candidate->fly.expandedsag->movecode==movecode)
					return candidate->fly.expandedsag;
			if (movecode==candidate->movecode)
				return candidate;
		}
	return NULL;
}

AirStrucPtr	AirStruc::FindLeadCandidate()
{
	AirStrucPtr candidate = NULL;
	if(leader)
		candidate = Leader();
	else
	if(position() == 2)
		candidate = fly.leadelt();
	else if(fly.leadflight)
	{
		candidate = fly.leadflight->GetLeadAc();
		if(formpos == 0)
		{
			if(Distance3DSquared(FindDesPos()) > FP(MILES30 + desposrange) * FP(MILES30 + desposrange))
				if(Distance3DSquared(&candidate->World) > FP(MILES30) * FP(MILES30))
					candidate = NULL;
		}
	}

	return(candidate);
}

AirStrucPtr	AirStruc::FindFormpos0()
{
	if((fly.numinsag) && (fly.expandedsag))
		return(fly.expandedsag);

 	AirStrucPtr ac = this;

	if((ac->formpos) && (ac->leader))
		ac = ac->Leader();

	if((ac->formpos) && (ac->fly.leadflight))
		ac = ac->fly.leadflight;

	if((ac->formpos) && (!ac->Status.deadtime))
		INT3;
	return(ac);
}

void MoveAirStruc::AutoFollowWp ()

{

	if((classtype->visible == ME110) && (!fly.numinsag) && waypoint && (waypoint->wpname == WPNAME_PatrolS))
		int donothingforabreakpoint0 = 0;

	SWord flightpos = position();
	if (!waypoint)
	{
		_Error.EmitSysErr("Should never run out of waypoints while in autofollowwp");
		ExecuteWayPointAction ();
	}

	AirStrucPtr MyLeader;
	if((MyLeader = FlyEscortTo())!=NULL)
	{
		AutoFollowWpWing (MyLeader);
	}
	else
	{
		bool nth_frame = !TimeLeft();

		if((information != IF_ALLGOOD) || (nth_frame))
		{
			Coords3D* dp;
			dp=InterceptandRangeFindDesPosAndVel();

			if((!(information & IF_NOCLIMB)) || (nth_frame))
			{
				SWord LocalBestClimbPitch = CalcBestClimbPitch();

				if (PitchIntercept > (Angles)LocalBestClimbPitch)
			 		PitchIntercept = (Angles)LocalBestClimbPitch;

				if (Range > MILES01)
				{
					if((SWord(PitchIntercept) > 0) && (SWord(PitchIntercept) < LocalBestClimbPitch))
					{
						ULong MinVel = CalcBestClimbSpeed();
						if(slowdownleader) MinVel -= 100000;
						if(vel_ >= MinVel)
							PitchIntercept = (Angles)LocalBestClimbPitch;
					}
				}		
				else if(((hdg-HdgIntercept)-ANGLES_90Deg)<<ANGLES_180Deg)
					PitchIntercept = ANGLES_0Deg;

				if(AutoCalcPitch())
					information = InFormation(UWord(information) | UWord(IF_NOCLIMB));
				else
				{
					information = InFormation(UWord(information) & (UWord(IF_ALLGOOD) - UWord(IF_NOCLIMB)));
					information = InFormation(UWord(information) & (UWord(IF_ALLGOOD) - UWord(IF_NOACCEL)));
				}

			}


			if((!(information & IF_NOTURN)) || (nth_frame))
			{
				if((Range < MILES01) && (((hdg-HdgIntercept)-ANGLES_90Deg)<<ANGLES_180Deg))
					HdgIntercept = hdg;

				if(CalcHdgRollLimited())
					information = InFormation(UWord(information) | UWord(IF_NOTURN));
				else
					information = InFormation(UWord(information) & (UWord(IF_ALLGOOD) - UWord(IF_NOTURN)));

				SWord MaxAng = ANGLES_30Deg;
				if(((formation & FORMTYPE_WING) == FTW_SCWARM) || ((formation & FORMTYPE_WING) == FTW_BSCRWARM))
					MaxAng = ANGLES_60Deg;
				else
				{
					if(Range < 1000000)
						MaxAng = ANGLES_45Deg;
					if(Range < 600000)
						MaxAng = ANGLES_60Deg;
				}
				if(Range < 300000)
					MaxAng = ANGLES_75_5Deg;

				if(SWord(roll) > MaxAng)
					roll = Angles(MaxAng);
				if(SWord(roll) < -MaxAng)
					roll = Angles(-MaxAng);

			}


			if((!(information & IF_NOACCEL)) || (nth_frame))
			{
				if(CalcVelAlt())
					information = InFormation(UWord(information) | UWord(IF_NOACCEL));
				else
					information = InFormation(UWord(information) & (UWord(IF_ALLGOOD) - UWord(IF_NOACCEL)));

			}


			if(nth_frame)
			{
				if((waypoint) && (!formpos) && (fly.leadflight) && (fly.leadflight->waypoint == waypoint->NextWP(this)))
				{
					if(information)
						desposrange+=METRES10KM;
					else
						desposrange+=MILES01;
				}

				{
					Range -= dp->Y-World.Y;
					if (ReachedDesPos ())
					{
						ExecuteWayPointAction ();
					}

				}

				if(Range > METRES5000)
					SetManoeuvreTime(10*SECS100);
				else
				{
					if(Range > METRES500)
						SetManoeuvreTime(SECS100);
					else
						SetManoeuvreTime(1);
				}
			}
			
			CalcXYZVel();
		}

		if(!(fly.pModel->FrameCount & 0x7ff))
			ai.DesEta() = 0;

		FP messagedist;
		FP olddist = 0.0;
		if(Range < METRES2500 + desposrange)
		{
			messagedist = vel_ * (1500.0 / 10000.0) + desposrange;
			olddist = Distance3DSquared(&despos);
			if(olddist < messagedist)
				olddist = 0.0;
		}

		NewPosition ();
		SetFlightParams ();

		if(		(olddist != 0.0)
			&&	(olddist > messagedist * messagedist)
			&&	(Distance3DSquared(&despos) < messagedist * messagedist)	)
			if(		(waypoint->NextWP(this))
				&&	((waypoint->action == wpacnoactionno) || (waypoint->action == wpstartloopno) || (waypoint->action == wpstoploopchkno))	)
			{
				AirStrucPtr callee = PlayerInGroup();
				if(!callee)
					callee = FindBuddy();
				if(callee)
					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_WARNNEWWAYPOINT, MSG_WARN_HEADING, *this, waypoint->NextWP(this), callee));
			}

	}
}

void MoveAirStruc::AutoCrossOverTurn()
{
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			int flightpos = position();

			if(flightpos == 0)
			{
				manoeuvretime = 0;
				InterceptandRange(FindDesPos ());
				SWord dhdg = HdgIntercept - hdg;
				Float sdhdg, cdhdg;
				Math_Lib.high_sin_cos(Angles(dhdg), sdhdg, cdhdg);
				ai.desiredhdg = HdgIntercept;

				AirStrucPtr ac;

				for(ac = Follower(); ac; ac = ac->Follower())
				{
					SWord formationpos = (ac->formpos&InWingMAX) - 1; 
					FP size = ((ANGLES_FRACT/5)+(ANGLES_FRACT*4*52/5)/SHAPESTUFF.GetShapePtr(ac->shape)->Size);
					size *= (1.0 / 32768.0);

					FormationTypeIndex oldformation = formation%FTI_SCWARM_SWAPPING_FLAG;

					ANGLES brg  = ANGLES_0Deg + Aircraft_Formations[oldformation]->wingpos [formationpos].bearing;
					SLong range = Aircraft_Formations[oldformation]->wingpos [formationpos].range;
					Float sin, cos;
					Math_Lib.high_sin_cos(brg, sin, cos);
					SLong dx = FP(range) * sin * size;
					SLong dz = FP(range) * cos * size;
					Float dt = (FP(dx) * (cdhdg + 1.0) / sdhdg + FP(dz)) * 10000.0 / FP(ac->vel_);
					if(dhdg < 0) dt *= -1;
					ac->manoeuvretime = ac->leader->manoeuvretime + dt;
				}

				SWord mintime = 0;
				for(ac = this; ac; ac = ac->Follower())
					if(SWord(ac->manoeuvretime) < mintime)
						mintime = SWord(ac->manoeuvretime);

 				for(ac = this; ac; ac = ac->Follower())
				{
					ac->manoeuvretime -= mintime;
					ac->ai.ManStep = PHASE1;
					if(ac->information)
						ac->information = IF_NEAR_POS;
				}
			}
			break;
		}

		case PHASE1:
		{
			PitchIntercept = ANGLES_0Deg;
			AutoCalcPitch();
			SimpleMoveToRoll(ANGLES_0Deg);
			hdg += Angles(CalcHdg() );
			CalcVelAlt();
			CalcXYZVel();
			if(!TimeLeft())
				ai.ManStep = PHASE2;
			break;
		}

		case PHASE2:
		{
			
			if(formpos)
				HdgIntercept = fly.leadflight->ai.desiredhdg;
			else
				HdgIntercept = ai.desiredhdg;

			SWord dHdg, dPitch;
			SLong dVel;
			WindTrackCorrection(vel_, HdgIntercept, PitchIntercept, dVel, dHdg, dPitch);
			HdgIntercept   += dHdg;
			PitchIntercept += dPitch;

			AutoCalcPitch();
			if(SWord(HdgIntercept - hdg) > 0)
				SimpleMoveToRoll(13653);
			else
				SimpleMoveToRoll(-13653);

			hdg += Angles(CalcHdg());
			CalcVelAlt();
			CalcXYZVel();

			SWord dhdg = HdgIntercept - hdg;
			if((dhdg < ANGLES_10Deg) && (-dhdg < ANGLES_10Deg))
				ai.ManStep = PHASE3;
			break;
		}

		case PHASE3:
		{
			if(!position())
			{
				if((formation & FORMTYPE_WING) == FTW_SCWARM)
					formation = ((formation % FORMTYPE_WING) | FTW_BSCRWARM) % FTI_SCWARM_SWAPPING_FLAG;
				else
					formation = ((formation % FORMTYPE_WING) | FTW_SCWARM) % FTI_SCWARM_SWAPPING_FLAG;
			}
			else
			{
				AirStrucPtr lead = Leader();
				if(!lead)
					lead = fly.leadflight;

				if(!(lead->formation & FTI_SCWARM_SWAPPING_FLAG))
					formation = lead->formation;

				PitchIntercept = ANGLES_0Deg;
				AutoCalcPitch();
				SimpleMoveToRoll(ANGLES_0Deg);
				hdg += Angles(CalcHdg() );
				CalcVelAlt();
				CalcXYZVel();
			}
			break;
		}
	}

	NewPosition ();
	SetFlightParams ();
}

void	 MoveAirStruc::MoveMissionDiceThrow()
{
	movecode=AUTO_FOLLOWWP;
	information = IF_OUT_POS;
}

void	MoveAirStruc::AutoCommsAccel()
{

	Coords3D	*dpflyto;

	Float sinHdg,cosHdg;
	Range=METRES5000;
	Math_Lib.high_sin_cos(hdg,sinHdg,cosHdg);
	dpflyto=&despos;
	dpflyto->X=World.X + sinHdg * Range;
	dpflyto->Z=World.Z + cosHdg * Range;
	dpflyto->Y=World.Y;

	InterceptandRange (dpflyto);

	CalcXYZVel();
	NewPosition ();
}

void MoveAirStruc::AutoAccelerate()
{
	assert(ULong(this)==ULong(Manual_Pilot.ControlledAC2)&&"AutoAccelerate is for the piloted ac only");

	switch(Manual_Pilot.controlmode)
	{
		case ManualPilot::AUTOACCEL_FWD:
		{
			SimpleMoveToRoll(ANGLES_0Deg);
			if(World.Y > Land_Scape.GetGroundLevel(World) + FT_1000)
				PitchIntercept = ANGLES_0Deg;
			else
				PitchIntercept = Angles(CalcBestClimbPitch());
			AutoCalcPitch();
			CalcVelAlt();
			CalcXYZVel();
			NewPosition();
			SetFlightParams();
			break;
		}

		case ManualPilot::AUTOACCEL_MSG:
		{
			if(OverLay.message_target)
			{
				InterceptandRange(&OverLay.message_target->World);
				SWord bestpitch = CalcBestClimbPitch();
				if(SWord(PitchIntercept) > bestpitch)
					PitchIntercept = Angles(bestpitch);
				AutoCalcPitch();
				SLong desroll = 5 * (HdgIntercept - hdg);
				MODLIMIT(desroll, ANGLES_45Deg);
				SimpleMoveToRoll(desroll);
#if BOB_LINUX
				if (bob_accel_fix_on())
					hdg += CalcHdg();
				else
#endif
				CalcHdg();
				CalcVelAlt();
				CalcXYZVel();
				NewPosition();
				SetFlightParams();
				if(Range < 100000)
					OverLay.CancelAccel();
			}
			else
			{
				NewPosition();
				SetFlightParams();
				OverLay.CancelAccel();
			}
			break;
		}

		case ManualPilot::AUTOACCEL_WAYPT:
		case ManualPilot::AUTOACCEL_MISS:
		case ManualPilot::AUTOACCEL_HOME:
		{
			if((vel_ < classtype->minvel) || (World.Y < fly.pModel->GroundHeight + FT_100))
			{
				if(vel_ < classtype->minvel)
					PitchIntercept = ANGLES_0Deg;
				else
					PitchIntercept = Angles(CalcBestClimbPitch());

				AutoCalcPitch();
				SimpleMoveToRoll(ANGLES_0Deg);
				CalcVelAlt();
				CalcXYZVel();
				NewPosition();
				SetFlightParams();
			}
			else
#if BOB_LINUX
			if (Manual_Pilot.controlmode == ManualPilot::AUTOACCEL_HOME && ai.homebase && bob_accel_fix_on())
			{
				COORDS3D home = ai.homebase->World;
				home.Y += METRES1000;
				InterceptandRange(&home);
				SWord bestpitch = CalcBestClimbPitch();
				if(SWord(PitchIntercept) > bestpitch)
					PitchIntercept = Angles(bestpitch);
				AutoCalcPitch();
				SLong desroll = 5 * SWord(HdgIntercept - hdg);
				MODLIMIT(desroll, ANGLES_45Deg);
				SimpleMoveToRoll(desroll);
				hdg += CalcHdg();
				CalcVelAlt();
				CalcXYZVel();
				NewPosition();
				SetFlightParams();
				FP dx = FP(World.X - home.X), dz = FP(World.Z - home.Z);
				if (dx * dx + dz * dz < FP(METRES3000) * FP(METRES3000))
				{
					WayPointPtr land = waypoint;
					while (land && land->action != wpalandingno && land->wpname != WPNAME_Landing)
					{
						WayPointPtr n = land->NextWP(AirStrucPtr(this));
						land = (n == land) ? NULL : n;
					}
					if (land)
					{
						waypoint = land;
						if (Persons2::PlayerGhostAC && Persons2::PlayerGhostAC != this)
							Persons2::PlayerGhostAC->waypoint = land;
						ExecuteWayPointAction();
					}
					if (Manual_Pilot.controlmode == ManualPilot::AUTOACCEL_HOME)
						OverLay.CancelAccel();
				}
			}
			else
#endif
				AutoFollowWp();
			fly.pModel->Instruments(this);
			break;
		}
	}

	if((vel_ > classtype->minvel) || (World.Y < fly.pModel->GroundHeight + FT_100))
	{
		AircraftAnimData* adptr = (AircraftAnimData*)Anim;
		if((adptr->acleglowerl != 255) || (adptr->acleglowerr != 255))
			fly.pModel->GearUp(this);
	}

	if(movecode != AUTO_ACCELERATE)
		OverLay.CancelAccel();
}

void MoveAirStruc::AutoCrashSkid()
{
	switch(ai.ManStep)
	{
		case 0:
		{
			fly.thrustpercent = 0;
			fly.rpm  = 0;
			fly.rpm1 = 0;
			AircraftAnimData* adptr = (AircraftAnimData*)Anim;
			adptr->acrpm  = 0;
			adptr->acrpm1 = 0;
			SHAPE.ForceDamage(*this, *this, &adptr->FRONT, BitStates(254));
			ai.ManStep = 1;
		}

		case 1:
		{
			vel_ -= 2500;
			SWord desroll = ANGLES_5Deg;
			if(SWord(roll) < 0)
				desroll = -ANGLES_5Deg;
			if(desroll > SWord(roll))
				roll += 1;
			else
				roll -= 1;
			if(SWord(pitch) > 0)
				pitch -= 1;
			else
				pitch += 1;
			hdg += roll / 1000;
			CalcXYZVel();
			NewDeadPosition();
			UByte texture;
			World.Y = _Collide.GroundAltitude(World, &texture) + 100;
			if(vel_ <= 0)
			{
				if(IsWater(texture))
				{
					ai.ManStep = 2;
					Trans_Obj.LaunchBubbles(*this, 1000, *currworld);
					SetManoeuvreTime(1000);
				}
				else
					ai.ManStep = 3;
			}
			break;
		}

		case 2:
		{
			World.Y -= 10;
			if(!TimeLeft())
				ai.ManStep = 3;
			break;
		}

		case 3:
		{
			SHAPE.DetatchAllVapourStreams(*this, 0);
			movecode = AUTO_NOPPILOT;
		}
	}

	UpdateDeathTime(DEADTIMEOUT_NORM);
}

void MoveAirStruc::AutoCrashRoll()
{

	SLong	groundlevel;										
	ANGLES	grndroll;											
	ANGLES	grndpitch;											
	Bool	onWater = FALSE;
	AreaType	theArea;
	UByte	slowshift;
	ANGLES	anglestep = (Angles)(Timer_Code.FRAMETIME * ANGLES_2Deg);
	AircraftAnimData	*adptr = (AircraftAnimData*) Anim;
	Bool	rolldone, pitchdone;


	_Collide.HaveWeLanded(*this,grndpitch,grndroll,TRUE);
	groundlevel = fly.pModel->GroundHeight;

	slowshift = 4;
	theArea = (AreaType)Three_Dee.GetLandType();
	if ( IsWater(theArea) )
	{
		onWater = TRUE;
		slowshift += 6;
	}

	SWord	tmproll, tmppitch;
	SLong	crashtime = fly.pModel->CrashTime;

	World.Y = groundlevel;

	fly.rpm /= 2;
	fly.rpm1 /= 2;			

	if (this == Persons2::PlayerSeenAC)
	{
		EngineInfo	left_engine;

		left_engine.rpm_starter = 0;
		left_engine.rattle = 0;			
		left_engine.cockpitnobble = 0;
		left_engine.rpm_engine = fly.rpm;
		left_engine.velocity = vel_;

		_Miles.PlayEngine(this,left_engine,left_engine);
	}

	if (vel_ > 0)
	{
		ANGLES	oldhdg = hdg;

		vel_ -= (Timer_Code.FRAMETIME << slowshift) * 1000;

		anglestep += ((anglestep * vel_) / 500000);

		if (adptr->RIGHTWINGIN == BS_DEAD)						
		{
			hdg += ANGLES_45Deg;
			roll += anglestep;

			tmproll = roll;
			if (tmproll < -ANGLES_90Deg)
				SHAPE.ForceDamage(*this,*this,&adptr->LEFTWINGOUT,BS_DEAD);
		}
		else
		{
			if (adptr->LEFTWINGIN == BS_DEAD)						
			{
				hdg -= ANGLES_45Deg;
				roll -= anglestep;

				tmproll = roll;
				if (tmproll > ANGLES_90Deg)
					SHAPE.ForceDamage(*this,*this,&adptr->RIGHTWINGOUT,BS_DEAD);
			}
		}

		CalcXYZVel();
 		NewDeadPosition ();	

		hdg = oldhdg;
	}
	else
	{
		SWord	maxangle = ANGLES_170Deg;
		bool	tipleft = false;

		if (Trans_Obj.View_Object && (this==Manual_Pilot.ControlledAC2))
			Trans_Obj.View_Object->SetToDeathView(DEATH_NORMAL);

		if (this == Manual_Pilot.ControlledAC2)
			_Miles.StopEngine();

		SHAPE.DetatchAllVapourStreams(*this,0);			
		adptr->hasdust = FALSE;

		tmproll = roll;
		tmppitch = pitch;

		if ((adptr->RIGHTWINGIN == BS_DEAD) && (tmproll < ANGLES_45Deg))
		{
			maxangle = ANGLES_0Deg;
			tipleft = true;
		}
		else
		{
			if ((adptr->LEFTWINGIN == BS_DEAD) && (tmproll > -ANGLES_45Deg))
				maxangle = ANGLES_0Deg;
			else
				tipleft = true;
		}

		if (tipleft == false)
		{
			if (tmproll >= maxangle)
				rolldone = TRUE;
			else
			{
				anglestep = (Angles) (ANGLES_1Deg * crashtime);

				roll+=anglestep;
				rolldone = FALSE;
			}
		}
		else
		{
			if (tmproll <= -maxangle)
				rolldone = TRUE;
			else
			{
				anglestep = (Angles) (ANGLES_1Deg * crashtime);

				roll-=anglestep;
				rolldone = FALSE;
			}
		}

		if (tmppitch < ANGLES_170Deg)
		{
			anglestep = (Angles) (ANGLES_1Deg * crashtime);

			tmppitch += anglestep;
			pitchdone = FALSE;
		}
		else
			pitchdone = TRUE;

		if (rolldone && pitchdone)
		{
			Trans_Obj.LaunchDirtMedium(*this,*currworld);
			movecode = AUTO_NOPPILOT;

			if (this == Manual_Pilot.ControlledAC2)
				GR_Quit3DNow=CRASHED_ALIVE;
		}

		UpdateDeathTime(DEADTIMEOUT_NORM);
	}
}

void MoveAirStruc::AutoCrashBelly()
{

}

void MoveAirStruc::AutoCrashDitch()
{

}

void MoveAirStruc::AutoCrashOneWheel()
{
	COORDS3D AcPos = World;
	if(World.Y > 5000)
		AcPos.Y = World.Y - 5000;
	else AcPos.Y = 0;
	SLong GroundHeight = _Collide.GroundAltitude(AcPos);
	AircraftAnimData* adptr = (AircraftAnimData*)Anim;
	
	fly.rpm /= 2;
	fly.rpm1 /= 2;

	if (this == Persons2::PlayerSeenAC)
	{
		EngineInfo	left_engine;

		left_engine.rpm_starter = 0;
		left_engine.rattle = 0;			
		left_engine.cockpitnobble = 0;
		left_engine.rpm_engine = fly.rpm;
		left_engine.velocity = vel_;

		_Miles.PlayEngine(this,left_engine,left_engine);
	}

	UpdateDeathTime(DEADTIMEOUT_DELAYED);

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			if(vel_ > 0)
			AddAccel2Vel(-1000);
			Float sin, cos;
			Math_Lib.high_sin_cos(hdg, sin, cos);
			vel_x = vel_ * sin;
			vel_y = 0;
			vel_z = vel_ * cos;
			NewDeadPosition();

			if(SWord(pitch) > ANGLES_0Deg + classtype->deckangle)
				pitch -= (ANGLES_10Deg * Timer_Code.FRAMETIME) / 100;
			if(SWord(pitch) < ANGLES_0Deg + classtype->deckangle)
				pitch += (ANGLES_10Deg * Timer_Code.FRAMETIME) / 100;

			bool leftup  = false;
			bool rightup = false;
			
			AircraftAnimData* adptr = (AircraftAnimData*)Anim;
			if(adptr->acleglowerl != 0)
				leftup = true;
			if(adptr->acleglowerr != 0)
				rightup = true;
					 
			COORDS3D coords, offset, PushedOffset;
			if(leftup)
			{
				SHAPE.GetContactPoint((itemptr)this, CT_WHLRIGHT, coords, offset, PushedOffset);
				World.Y += GroundHeight - coords.Y;

				roll -= (ANGLES_10Deg * Timer_Code.FRAMETIME) / 100;
				SHAPE.GetContactPoint((itemptr)this, CT_LEFT, coords, offset, PushedOffset);
				if(coords.Y < GroundHeight)
					ai.ManStep = PHASE1;
			}
			else
			{
				SHAPE.GetContactPoint((itemptr)this, CT_WHLLEFT, coords, offset, PushedOffset);
				World.Y += GroundHeight - coords.Y;

				roll += (ANGLES_10Deg * Timer_Code.FRAMETIME) / 100;
				SHAPE.GetContactPoint((itemptr)this, CT_RIGHT, coords, offset, PushedOffset);
				if(coords.Y < GroundHeight)
					ai.ManStep = PHASE1;
			}

			SetFlightParams();
			break;
		}

		case PHASE1:
		{
			SetManoeuvreTime(500);
			ai.ManStep = PHASE2;
			ai.desiredhdg = hdg;
			ai.desiredrange = vel_;
			adptr->hasdust = TRUE;

			if (vel_ > 50000)
				Trans_Obj.LaunchExplodePuff(this,500,DRTSML,450,*mobileitem::currworld);
		}

		case PHASE2:
		{
			if(SWord(pitch) > ANGLES_0Deg + classtype->deckangle)
				pitch -= (ANGLES_10Deg * Timer_Code.FRAMETIME) / 100;
			if(SWord(pitch) < ANGLES_0Deg + classtype->deckangle)
				pitch += (ANGLES_10Deg * Timer_Code.FRAMETIME) / 100;

			AddAccel2Vel(-5000);

			bool leftup  = false;
			bool rightup = false;
			
			if(adptr->acleglowerl != 0)
				leftup = true;
			if(adptr->acleglowerr != 0)
				rightup = true;

			SWord velhdg;
			COORDS3D coords, offset, PushedOffset;
			if(leftup)
			{
				SHAPE.GetContactPoint((itemptr)this, CT_WHLRIGHT, coords, offset, PushedOffset);
				World.Y += GroundHeight - coords.Y;
				SHAPE.GetContactPoint((itemptr)this, CT_LEFT, coords, offset, PushedOffset);
				if(coords.Y > GroundHeight)
					roll -= (ANGLES_10Deg * Timer_Code.FRAMETIME) / 100;
				else
				{
					roll += (ANGLES_10Deg * Timer_Code.FRAMETIME) / 100;
					if(adptr->LEFTWHEEL < BS_DEAD)
						SHAPE.ForceDamage(*this, *this, &adptr->LEFTWHEEL, BS_DEAD);
					if(adptr->LEFTWINGOUT < BS_DAMLV2)
						SHAPE.ForceDamage(*this, *this, &adptr->LEFTWINGOUT, BS_DAMLV2);
				}

				hdg    = ai.desiredhdg - Angles((ANGLES_135Deg * (500 - manoeuvretime)) / 500);
				velhdg = ai.desiredhdg - Angles((ANGLES_45Deg  * (500 - manoeuvretime)) / 500);
			}
			else
			{
				SHAPE.GetContactPoint((itemptr)this, CT_WHLLEFT, coords, offset, PushedOffset);
				World.Y += GroundHeight - coords.Y;
				SHAPE.GetContactPoint((itemptr)this, CT_RIGHT, coords, offset, PushedOffset);
				if(coords.Y > GroundHeight)
					roll += (ANGLES_10Deg * Timer_Code.FRAMETIME) / 100;
				else
				{
					if (Math_Lib.rnd() < 1024)
						Trans_Obj.LaunchHitGrass(this,GroundHeight,*mobileitem::currworld);

					roll -= (ANGLES_10Deg * Timer_Code.FRAMETIME) / 100;
					if(adptr->RIGHTWHEEL < BS_DEAD)
						SHAPE.ForceDamage(*this, *this, &adptr->RIGHTWHEEL, BS_DEAD);
					if(adptr->RIGHTWINGOUT < BS_DAMLV2)
						SHAPE.ForceDamage(*this, *this, &adptr->RIGHTWINGOUT, BS_DAMLV2);
				}

				hdg    = ai.desiredhdg + Angles((ANGLES_135Deg * (500 - manoeuvretime)) / 500);
				velhdg = ai.desiredhdg + Angles((ANGLES_45Deg  * (500 - manoeuvretime)) / 500);
			}

			vel_ = (ai.desiredrange * manoeuvretime) / 500;
			Float sin, cos;
			Math_Lib.high_sin_cos(Angles(velhdg), sin, cos);
			vel_x = vel_ * sin;
			vel_y = 0;
			vel_z = vel_ * cos;
			NewDeadPosition();

			if(!TimeLeft())
			{
				ai.ManStep = PHASE3;
				adptr->hasdust = FALSE;
			}

			SetFlightParams();
			break;
		}

		case PHASE3:
		{
			vel_x = vel_y = vel_z = vel_ = 0;
		}
	}
}

void MoveAirStruc::AutoCrashNose()
{
	COORDS3D AcPos = World;
	if(World.Y > 5000)
		AcPos.Y = World.Y - 5000;
	else AcPos.Y = 0;
	SLong GroundHeight = _Collide.GroundAltitude(AcPos);
	
	fly.rpm /= 2;
	fly.rpm1 /= 2;

	if (this == Persons2::PlayerSeenAC)
	{
		EngineInfo	left_engine;

		left_engine.rpm_starter = 0;
		left_engine.rattle = 0;			
		left_engine.cockpitnobble = 0;
		left_engine.rpm_engine = fly.rpm;
		left_engine.velocity = vel_;

		_Miles.PlayEngine(this,left_engine,left_engine);
	}

	UpdateDeathTime(DEADTIMEOUT_DELAYED);

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			Float sin, cos;
			Math_Lib.high_sin_cos(hdg, sin, cos);
			vel_x = vel_ * sin;
			vel_y = 0;
			vel_z = vel_ * cos;
			NewDeadPosition();

			pitch -= (ANGLES_10Deg * Timer_Code.FRAMETIME) / 100;
			COORDS3D coords, offset, PushedOffset;
			SHAPE.GetContactPoint((itemptr)this, CT_WHLLEFT, coords, offset, PushedOffset);
			SLong lwheel = coords.Y;
			SHAPE.GetContactPoint((itemptr)this, CT_WHLRIGHT, coords, offset, PushedOffset);
			SLong rwheel = coords.Y;
			if(lwheel > rwheel)
			{
				World.Y += GroundHeight - rwheel;
				roll -= (ANGLES_30Deg * Timer_Code.FRAMETIME) / 100;
			}
			else
			{
				World.Y += GroundHeight - lwheel;
				roll += (ANGLES_30Deg * Timer_Code.FRAMETIME) / 100;
			}
			SHAPE.GetContactPoint((itemptr)this, CT_WHLFRONT, coords, offset, PushedOffset);
			SLong prop = coords.Y;
			if(prop < GroundHeight)
			{
				ai.ManStep = PHASE1;
				SetManoeuvreTime(256);

				if (Math_Lib.rnd() < 1024)
					Trans_Obj.LaunchHitGrass(this,GroundHeight,*mobileitem::currworld);
			}

			SetFlightParams();
			break;
		}

		case PHASE1:
		{
			Float sin, cos;
			Math_Lib.high_sin_cos(hdg, sin, cos);
			vel_x = vel_ * sin;
			vel_y = 0;
			vel_z = vel_ * cos;
			NewDeadPosition();

			if (vel_ > 50000)
				Trans_Obj.LaunchExplodePuff(this,500,DRTSML,450,*mobileitem::currworld);

			COORDS3D coords, offset, PushedOffset;
			SHAPE.GetContactPoint((itemptr)this, CT_FRONT, coords, offset, PushedOffset);
			SLong prop = coords.Y;
			if(prop > GroundHeight)
				pitch -= (ANGLES_10Deg * Timer_Code.FRAMETIME) / 100;
			SHAPE.GetContactPoint((itemptr)this, CT_WHLLEFT, coords, offset, PushedOffset);
			SLong lwheel = coords.Y;
			SHAPE.GetContactPoint((itemptr)this, CT_WHLRIGHT, coords, offset, PushedOffset);
			SLong rwheel = coords.Y;
			if(lwheel > rwheel)
			{
				World.Y += GroundHeight - rwheel;
				roll -= (ANGLES_30Deg * Timer_Code.FRAMETIME) / 100;
			}
			else
			{
				World.Y += GroundHeight - lwheel;
				roll += (ANGLES_30Deg * Timer_Code.FRAMETIME) / 100;
			}

			if(TimeLeft())
			{
				AircraftAnimData* adptr = (AircraftAnimData*)Anim;
				if(adptr->FRONT != BS_DAMLV2)
					SHAPE.ForceDamage(*this, *this, &adptr->FRONT, BS_DAMLV2);
				adptr->acrpm = 128 * manoeuvretime / 200;
				vel_ -= (vel_ * Timer_Code.FRAMETIME) / manoeuvretime;
				if (vel_ <= 0)
					vel_x = vel_y = vel_z = vel_ = 0;
			}
			else
			{
				AircraftAnimData* adptr = (AircraftAnimData*)Anim;
				adptr->acrpm = 0;
				adptr->acrpm1 = 0;
				ai.ManStep = PHASE2;
			}

			SetFlightParams();
			break;
		}

		case PHASE2:
		{
			vel_x = vel_y = vel_z = vel_ = 0;
		}
	}
}

void MoveAirStruc::AutoCrashFlip()
{
	COORDS3D AcPos = World;
	if(World.Y > 5000)
		AcPos.Y = World.Y - 5000;
	else AcPos.Y = 0;
	SLong GroundHeight = _Collide.GroundAltitude(AcPos);
	AircraftAnimData* adptr = (AircraftAnimData*)Anim;

	fly.rpm /= 2;
	fly.rpm1 /= 2;			

	UpdateDeathTime(DEADTIMEOUT_DELAYED);

	if (this == Persons2::PlayerSeenAC)
	{
		EngineInfo	left_engine;

		left_engine.rpm_starter = 0;
		left_engine.rattle = 0;			
		left_engine.cockpitnobble = 0;
		left_engine.rpm_engine = fly.rpm;
		left_engine.velocity = vel_;

		_Miles.PlayEngine(this,left_engine,left_engine);
	}

	if (vel_ > 50000)
		Trans_Obj.LaunchExplodePuff(this,500,DRTSML,450,*mobileitem::currworld);

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			FP mantime = 128.0 * (1.0 + FP(SWord(pitch)) / FP(ANGLES_90Deg));
			SetManoeuvreTime(UWord(mantime));
			ai.ManStep = PHASE1;
			adptr->acrpm = 0;
			adptr->acrpm1 = 0;
			adptr->hasdust = TRUE;
			SHAPE.ForceDamage(*this, *this, &adptr->FRONT, BS_DAMLV2);
		}

		case PHASE1:
		{
			Float sin, cos;
			Math_Lib.high_sin_cos(hdg, sin, cos);
			vel_x = vel_ * sin;
			vel_y = 0;
			vel_z = vel_ * cos;
			NewDeadPosition();

			SLong deltapitch = (ANGLES_90Deg * Timer_Code.FRAMETIME) / 128;
			pitch -= deltapitch;
			COORDS3D coords, offset, PushedOffset;
			SHAPE.GetContactPoint((itemptr)this, CT_WHLLEFT, coords, offset, PushedOffset);
			SLong lowest = coords.Y;
			SHAPE.GetContactPoint((itemptr)this, CT_WHLRIGHT, coords, offset, PushedOffset);
			if(coords.Y < lowest)
				lowest = coords.Y;
			SHAPE.GetContactPoint((itemptr)this, CT_FRONT, coords, offset, PushedOffset);
			if(coords.Y < lowest)
				lowest = coords.Y;

			World.Y += GroundHeight - lowest;

			if(vel_ > 0)
				AddAccel2Vel(-10000);
			else
				vel_x = vel_y = vel_z = vel_ = 0;
				
			if(!TimeLeft())
			{
				ai.ManStep = PHASE2;
				SetManoeuvreTime(255);
				hdg += ANGLES_180Deg;
				roll += ANGLES_180Deg;
			}

			SetFlightParams();
			break;
		}

		case PHASE2:
		{
			Float sin, cos;
			Math_Lib.high_sin_cos(hdg, sin, cos);
			vel_x = vel_ * -sin;
			vel_y = 0;
			vel_z = vel_ * -cos;
			NewDeadPosition();

			COORDS3D coords, offset, PushedOffset;
			SHAPE.GetContactPoint((itemptr)this, CT_LEFT, coords, offset, PushedOffset);
			SLong lwing = coords.Y;
			SLong lowest = lwing;
			SHAPE.GetContactPoint((itemptr)this, CT_RIGHT, coords, offset, PushedOffset);
			SLong rwing = coords.Y;
			if(rwing < lowest)	lowest = rwing;
			SHAPE.GetContactPoint((itemptr)this, CT_FRONT, coords, offset, PushedOffset);
			SLong nose = coords.Y;
			if(nose < lowest)	lowest = nose;
			SHAPE.GetContactPoint((itemptr)this, CT_BACK, coords, offset, PushedOffset);
			SLong back = coords.Y;
			if(back < lowest)	lowest = back;

			World.Y += GroundHeight - lowest;

			SLong deltapitch = (ANGLES_45Deg * Timer_Code.FRAMETIME) / 100;
			if(nose < back)
				pitch += deltapitch;
			else
				pitch -= deltapitch;

			if(lwing < rwing)
				roll -= (ANGLES_45Deg * Timer_Code.FRAMETIME) / 100;
			else
				roll += (ANGLES_45Deg * Timer_Code.FRAMETIME) / 100;

			if(vel_ > 0)
			{
				if(lowest == lwing)
					hdg += (ANGLES_10Deg * Timer_Code.FRAMETIME) / 100;
				if(lowest == rwing)
					hdg -= (ANGLES_10Deg * Timer_Code.FRAMETIME) / 100;

				AddAccel2Vel(-10000);
			}
			else
			{
				vel_x = vel_y = vel_z = vel_ = 0;
				if(!TimeLeft())
				{
					ai.ManStep = PHASE3;
					adptr->hasdust = FALSE;
				}
			}

			SetFlightParams();
			break;
		}

		case PHASE3:
		{
			vel_x = vel_y = vel_z = vel_ = 0;
		}

	}
}

void MoveAirStruc::AutoCrashTumble()
{
	COORDS3D AcPos = World;
	if(World.Y > 5000)
		AcPos.Y = World.Y - 5000;
	else AcPos.Y = 0;
	UByte onwater;
	SLong GroundHeight = _Collide.GroundAltitude(AcPos, &onwater);
	if((onwater == AT_sea) || (onwater == AT_stream))
		onwater = 1;
	else
		onwater = 0;

	AircraftAnimData* adptr = (AircraftAnimData*)Anim;
	
	fly.rpm /= 2;
	fly.rpm1 /= 2;			

	if (this == Persons2::PlayerSeenAC)
	{
		EngineInfo	left_engine;

		left_engine.rpm_starter = 0;
		left_engine.rattle = 0;			
		left_engine.cockpitnobble = 0;
		left_engine.rpm_engine = fly.rpm;
		left_engine.velocity = vel_;

		_Miles.PlayEngine(this,left_engine,left_engine);
	}

	UpdateDeathTime(DEADTIMEOUT_DELAYED);

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			SHAPE.ForceDamage(*this, *this, &adptr->FRONT, BS_DAMLV2);
			vel_y = 0;
			adptr->hasdust = TRUE;
			ai.ManStep = PHASE1;
			ai.desiredhdg = hdg;

			if((vel_ > 50000) && (!onwater))
				Trans_Obj.LaunchExplodePuff(this,500,DRTSML,450,*mobileitem::currworld);
		}

		case PHASE1:
		{
			COORDS3D coords, offset, PushedOffset, lowest;
			SHAPE.GetContactPoint((itemptr)this, CT_FRONT, coords, offset, PushedOffset);
			COORDS3D nose = coords;
			SHAPE.GetContactPoint((itemptr)this, CT_BACK, coords, offset, PushedOffset);
			COORDS3D tail = coords;
			SHAPE.GetContactPoint((itemptr)this, CT_LEFT, coords, offset, PushedOffset);
			COORDS3D lwing = coords;
			SHAPE.GetContactPoint((itemptr)this, CT_RIGHT, coords, offset, PushedOffset);
			COORDS3D rwing = coords;
			SHAPE.GetContactPoint((itemptr)this, CT_BELLY, coords, offset, PushedOffset);
			COORDS3D belly = coords;

			if(adptr->LEFTWINGOUT == BS_DEAD)
			{
				lwing.X = (lwing.X + belly.X) / 2;
				lwing.Y = (lwing.Y + belly.Y) / 2;
				lwing.Z = (lwing.Z + belly.Z) / 2;
			}
			if(adptr->RIGHTWINGOUT == BS_DEAD)
			{
				rwing.X = (rwing.X + belly.X) / 2;
				rwing.Y = (rwing.Y + belly.Y) / 2;
				rwing.Z = (rwing.Z + belly.Z) / 2;
			}

			lowest = nose;
			if(tail.Y < lowest.Y)	lowest = tail;
			if(lwing.Y < lowest.Y)	lowest = lwing;
			if(rwing.Y < lowest.Y)	lowest = rwing;
			if(belly.Y < lowest.Y)	lowest = belly;

			if(lowest.Y < GroundHeight)
			{
				if (Math_Lib.rnd() < 1024)
					Trans_Obj.LaunchHitGrass(this,GroundHeight,*mobileitem::currworld);

				if (vel_ > 50000)
					Trans_Obj.LaunchExplodePuff(this,500,DRTSML,450,*mobileitem::currworld);

				World.Y += GroundHeight - lowest.Y;
				vel_y = (10000 / 2) * (GroundHeight - lowest.Y) / Timer_Code.FRAMETIME;
				if(vel_y > 100000)
					vel_y = 100000;

				if(lowest.X == lwing.X)
				{
					if((_Analogue.FF_airframe) && (this == Persons2::PlayerSeenAC))
						_Analogue.FFstiff.SetZ(30000,  30000);

					if(adptr->LEFTWINGOUT != BS_DEAD)
					{
							SHAPE.ForceDamage(*this, *this, &adptr->LEFTWINGOUT, BS_DEAD);
					}
					else if(adptr->LEFTWINGIN != BS_DEAD)
						SHAPE.ForceDamage(*this, *this, &adptr->LEFTWINGIN, BS_DEAD);
					if(adptr->LEFTWHEEL != BS_DEAD)
						SHAPE.ForceDamage(*this, *this, &adptr->LEFTWHEEL, BS_DEAD);
				}
				else if(lowest.X == rwing.X)
				{
					if((_Analogue.FF_airframe) && (this == Persons2::PlayerSeenAC))
						_Analogue.FFstiff.SetZ(30000, -30000);

					if(adptr->RIGHTWINGOUT != BS_DEAD)
					{
							SHAPE.ForceDamage(*this, *this, &adptr->RIGHTWINGOUT, BS_DEAD);
					}
					else if(adptr->RIGHTWINGIN != BS_DEAD)
						SHAPE.ForceDamage(*this, *this, &adptr->RIGHTWINGIN, BS_DEAD);
					if(adptr->LEFTWHEEL != BS_DEAD)
						SHAPE.ForceDamage(*this, *this, &adptr->LEFTWHEEL, BS_DEAD);
				}
				else if(lowest.X == nose.X)
				{
					if((_Analogue.FF_airframe) && (this == Persons2::PlayerSeenAC))
						_Analogue.FFstiff.SetX(30000,  30000);

					if(adptr->FRONT != BS_DAMLV2)
						SHAPE.ForceDamage(*this, *this, &adptr->FRONT, BS_DAMLV2);
				}
				else if(lowest.X == tail.X)
				{
					if((_Analogue.FF_airframe) && (this == Persons2::PlayerSeenAC))
						_Analogue.FFstiff.SetX(30000, -30000);

					if(adptr->TAIL != BS_DEAD)
						SHAPE.ForceDamage(*this, *this, &adptr->TAIL, BS_DEAD);
				}
			}
			else
			{				
				vel_y -= 980.6 * Timer_Code.FRAMETIME;
				World.Y += vel_y * Timer_Code.FRAMETIME / 10000;
			}
			
			FP oldvel = vel_;
			AddAccel2Vel(-FP(vel_) * FP(vel_) * 4e-7);

			vel_x = FP(vel_x) * FP(vel_) / oldvel;
			vel_z = FP(vel_z) * FP(vel_) / oldvel;
			World.X += vel_x * Timer_Code.FRAMETIME / 10000;
			World.Z += vel_z * Timer_Code.FRAMETIME / 10000;
			uniqueID.changed = TRUE;

			if(vel_ < classtype->landingspeed / 8)
			{
				ai.ManStep = PHASE2;
				SetManoeuvreTime(500);
			}

			FP deltaang = vel_ * 0.0025 * Timer_Code.FRAMETIME;
			SWord dhdg = SWord(hdg) - SWord(ai.desiredhdg);
			Float sin, cos;
			Math_Lib.high_sin_cos(Angles(dhdg), sin, cos);
			roll -= deltaang * sin;
			pitch -= deltaang * cos;

			if(SWord(pitch) > ANGLES_90Deg)
			{
				pitch =  Angles(32767 - SWord(pitch));
				hdg   += ANGLES_180Deg;
				roll  += ANGLES_180Deg;
			}

			if(-SWord(pitch) > ANGLES_90Deg)
			{
				pitch =  Angles(-32767 - SWord(pitch));
				hdg   += ANGLES_180Deg;
				roll  += ANGLES_180Deg;
			}

			SetFlightParams();
			break;
		}

		case PHASE2:
		{
			COORDS3D coords, offset, PushedOffset, lowest;
			SWord sin, cos;
			FP temp =  ANGLES_60Deg * Timer_Code.FRAMETIME;
			temp    /= 100.0 * 32768.0;
			
			if(AbsAngle(SWord(roll)) > ANGLES_90Deg)
			{
				SHAPE.GetContactPoint((itemptr)this, CT_FRONT, coords, offset, PushedOffset);
				COORDS3D nose = coords;
				SHAPE.GetContactPoint((itemptr)this, CT_BACK, coords, offset, PushedOffset);
				COORDS3D tail = coords;
				SHAPE.GetContactPoint((itemptr)this, CT_LEFT, coords, offset, PushedOffset);
				COORDS3D lwing = coords;
				SHAPE.GetContactPoint((itemptr)this, CT_RIGHT, coords, offset, PushedOffset);
				COORDS3D rwing = coords;

				COORDS3D belly;
				if((adptr->LEFTWINGOUT == BS_DEAD) || (adptr->RIGHTWINGOUT == BS_DEAD))
					SHAPE.GetContactPoint((itemptr)this, CT_BELLY, belly, offset, PushedOffset);
				if(adptr->LEFTWINGOUT == BS_DEAD)
				{
					lwing.X = (lwing.X + belly.X) / 2;
					lwing.Y = (lwing.Y + belly.Y) / 2;
					lwing.Z = (lwing.Z + belly.Z) / 2;
				}
				if(adptr->RIGHTWINGOUT == BS_DEAD)
				{
					rwing.X = (rwing.X + belly.X) / 2;
					rwing.Y = (rwing.Y + belly.Y) / 2;
					rwing.Z = (rwing.Z + belly.Z) / 2;
				}
	
				Math_Lib.high_sin_cos(pitch, sin, cos);
				if((cos > 0) && (cos < 1638))	cos =  1638;
				if((cos > -1638) && (cos < 0))	cos = -1638;
				lowest = nose;
				if(tail.Y < lowest.Y)
				{
					pitch -= cos * temp;
					lowest = tail;
				}
				else
					pitch += cos * temp;
				
				Math_Lib.high_sin_cos(roll, sin, cos);
				if((cos > 0) && (cos < 1638))	cos =  1638;
				if((cos > -1638) && (cos < 0))	cos = -1638;
				if(rwing.Y < lwing.Y)
				{
					roll -= cos * temp;
					if(rwing.Y < lowest.Y)
						lowest = rwing;
				}
				else
				{
					roll += cos * temp;
					if(lwing.Y < lowest.Y)
						lowest = lwing;
				}
			}
			else
			{
				SHAPE.GetContactPoint((itemptr)this, CT_FRONT, coords, offset, PushedOffset);
				COORDS3D nose = coords;
				SHAPE.GetContactPoint((itemptr)this, CT_WHLBACK, coords, offset, PushedOffset);
				COORDS3D tail = coords;
				SHAPE.GetContactPoint((itemptr)this, CT_LEFT, coords, offset, PushedOffset);
				COORDS3D lwing = coords;
				SHAPE.GetContactPoint((itemptr)this, CT_RIGHT, coords, offset, PushedOffset);
				COORDS3D rwing = coords;
				SHAPE.GetContactPoint((itemptr)this, CT_BELLY, coords, offset, PushedOffset);
				COORDS3D belly = coords;

				if(adptr->LEFTWINGOUT == BS_DEAD)
				{
					lwing.X = (lwing.X + belly.X) / 2;
					lwing.Y = (lwing.Y + belly.Y) / 2;
					lwing.Z = (lwing.Z + belly.Z) / 2;
				}
				if(adptr->RIGHTWINGOUT == BS_DEAD)
				{
					rwing.X = (rwing.X + belly.X) / 2;
					rwing.Y = (rwing.Y + belly.Y) / 2;
					rwing.Z = (rwing.Z + belly.Z) / 2;
				}
	
				Math_Lib.high_sin_cos(pitch, sin, cos);
				if((cos > 0) && (cos < 1638))	cos =  1638;
				if((cos > -655) && (cos < 0))	cos = -1638;
				lowest = belly;
				if(tail.Y < lowest.Y)
				{
					pitch -= cos * temp;
					lowest = tail;
				}
				else if(nose.Y < lowest.Y)
				{
					pitch += cos * temp;
					lowest = nose;
				}

				
				Math_Lib.high_sin_cos(roll, sin, cos);
				if((cos > 0) && (cos < 1638))	cos =  1638;
				if((cos > -1638) && (cos < 0))	cos = -1638;
				if(rwing.Y < lwing.Y)
				{
					roll -= cos * temp;
					if(rwing.Y < lowest.Y)
						lowest = rwing;
				}
				else
				{
					roll += cos * temp;
					if(lwing.Y < lowest.Y)
						lowest = lwing;
				}
			}

			if(lowest.Y < GroundHeight)
			{
				if (vel_ > 50000)
					Trans_Obj.LaunchExplodePuff(this,500,DRTSML,450,*mobileitem::currworld);

				World.Y += GroundHeight - lowest.Y;
				vel_y = (10000 / 2) * (GroundHeight - lowest.Y) / Timer_Code.FRAMETIME;

				if (Math_Lib.rnd() < 1024)
					Trans_Obj.LaunchHitGrass(this,GroundHeight,*mobileitem::currworld);
			}
			else
			{				
				vel_y -= 980.6 * Timer_Code.FRAMETIME;
				World.Y += vel_y * Timer_Code.FRAMETIME / 10000;
			}

			FP oldvel = vel_;
			AddAccel2Vel(-5000);

			if(vel_ > 0)
			{
				vel_x = FP(vel_x) * FP(vel_) / oldvel;
				vel_z = FP(vel_z) * FP(vel_) / oldvel;
				World.X += (vel_x * Timer_Code.FRAMETIME) / 10000;
				World.Z += (vel_z * Timer_Code.FRAMETIME) / 10000;
				uniqueID.changed = TRUE;
			}
			else
				vel_x = vel_y = vel_z = vel_ = 0;

			if(!TimeLeft())
			{
				ai.ManStep = PHASE3;
				adptr->hasdust = FALSE;
			}
			SetFlightParams();
			break;
		}

		case PHASE3:
		{
			if (onwater)
				adptr->IsInvisible = true;

			vel_x = vel_y = vel_z = vel_ = 0;
			break;
		}
	}
}

void MoveAirStruc::AutoFollowTheLeader()
{
	ULong timer = (fly.pModel->FrameCount - uniqueID.count) * Timer_Code.FRAMETIME;
	ULong OnTailCount = ai.desiredalt;
	
	const ULong GOOD_RANGE = 25000;
	const SWord GOOD_ANGLE = ANGLES_45Deg;
	const UWord TOO_CLOSE  = 2000;
	const UWord TOO_FAR    = 50000;

	const ULong TRAINING_TIME  = 12000;
	const ULong	GOOD_ONTAILCOUNT =  9000;
	const ULong	BAD_ONTAILCOUNT  =  6000;
	
	if(timer == 0)
	{
		_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_FOLLOWLEADERINSTRUCT, MSG_FORMATIONFLYING_RPT, this, NULL, Persons2::PlayerGhostAC));
		ai.simpleacm = FALSE;
		Manual_Pilot.InitManualPilot(this);
		fly.pModel->bACM = TRUE;
		fly.pModel->UpdateModel(this);
		ai.manoeuvre = MANOEUVRE_STRAIGHTANDLEVEL;
		ai.ManStep = 0;
		OnTailCount = 0;
	}

	SetUnfriendly(Persons2::PlayerGhostAC);
	if((!Persons2::PlayerGhostAC) || (Persons2::PlayerGhostAC->Status.deadtime))
	{
		movecode = AUTO_FOLLOWWP;
		information = IF_OUT_POS;
		manoeuvretime = 0;
		AutoFollowWp();
		OnTailCount = 0;
		return;
	}

	InterceptandRange(ai.unfriendly);

	if(Range < GOOD_RANGE)
	{
		SWord dheadg = SWord(hdg) + ANGLES_180Deg - SWord(HdgIntercept);
		SWord dpitch = SWord(pitch) + SWord(PitchIntercept);
		if(	(dheadg < GOOD_ANGLE) && (-dheadg < GOOD_ANGLE) && (dpitch < GOOD_ANGLE) && (-dpitch < GOOD_ANGLE) )
			OnTailCount += Timer_Code.FRAMETIME;

		if((Range < TOO_CLOSE) && ((fly.pModel->FrameCount & 0xff) == 0)) 
		{
			_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_FOLLOWLEADERNEARHIT, MSG_FORMATIONFLYING_RPT, this, NULL, Persons2::PlayerGhostAC));
		}
	}
	else if(Range > TOO_FAR)
	{
		_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_LEFTBEHIND, MSG_FORMATIONFLYING_RPT, this, NULL, Persons2::PlayerGhostAC));
		timer = TRAINING_TIME;
		ai.manoeuvre = MANOEUVRE_SELECT;
	}

	switch(ai.manoeuvre)
	{
		case MANOEUVRE_SCISSORS:			ACMAS().Scissors();			break;
		case MANOEUVRE_MILDSCISSORS:		ACMAS().MildScissors();		break;
		case MANOEUVRE_SPLITS:				ACMAS().SplitS();			break;
		case MANOEUVRE_ZOOMANDDROP:			ACMAS().ZoomandDrop();		break;
		case MANOEUVRE_STRAIGHTANDLEVEL:	ACMAS().StraightandLevel();	break;
		case MANOEUVRE_STRAIGHTDIVE:		ACMAS().StraightDive();		break;
		case MANOEUVRE_REVERSETURN:			ACMAS().ReverseTurn();		break;
		case MANOEUVRE_JINK:				ACMAS().Jink();				break;
		case MANOEUVRE_BREAKTURN:			ACMAS().BreakTurn();		break;
		case MANOEUVRE_LAZYTURN:			ACMAS().LazyTurn();			break;
		case MANOEUVRE_BREAKLOW:			ACMAS().BreakLow();			break;
		case MANOEUVRE_BREAKHIGH:			ACMAS().BreakHigh();		break;
		case MANOEUVRE_BREAK90:				ACMAS().Break90();			break;
		case MANOEUVRE_HIGBARRELROLL:		ACMAS().HiGBarrelRoll();	break;
		case MANOEUVRE_UNBALANCEDFLIGHT:	ACMAS().UnBalancedFlight();	break;
		case MANOEUVRE_ZOOM:				ACMAS().Zoom();				break;
		case MANOEUVRE_GAINSPEED:			ACMAS().GainSpeed();		break;
		case MANOEUVRE_STEEPDIVE:			ACMAS().SteepDive();		break;
		case MANOEUVRE_CLIMBTURN:			ACMAS().ClimbTurn();		break;
		case MANOEUVRE_LOWALT:				ACMAS().LowAlt();			break;
	}

	if(World.Y < FT_1000)
		ai.manoeuvre = MANOEUVRE_LOWALT;

	Manual_Pilot.ACMManualPilot(this);	
	
	if(ai.manoeuvre == MANOEUVRE_SELECT)
		if(timer >= TRAINING_TIME)
		{
			if(OnTailCount > GOOD_ONTAILCOUNT)
				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_GOOD, MSG_FORMATIONFLYING_RPT, this, NULL, Persons2::PlayerGhostAC));
			else if(OnTailCount > BAD_ONTAILCOUNT)
				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_NOTBAD, MSG_FORMATIONFLYING_RPT, this, NULL, Persons2::PlayerGhostAC));
			else
				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_NOTGOOD, MSG_FORMATIONFLYING_RPT, this, NULL, Persons2::PlayerGhostAC));

			movecode = AUTO_FOLLOWWP;
			information = IF_OUT_POS;
			manoeuvretime = 0;

			OnTailCount = 0;
		}
		else
		{
			ai.ManStep = 0;
			switch(Math_Lib.rnd(19))
			{
				case 0:		ai.manoeuvre = MANOEUVRE_SCISSORS;			break;
				case 1:		ai.manoeuvre = MANOEUVRE_MILDSCISSORS;		break;
				case 2:		ai.manoeuvre = MANOEUVRE_SPLITS;			break;
				case 3:		ai.manoeuvre = MANOEUVRE_ZOOMANDDROP;		break;
				case 4:		ai.manoeuvre = MANOEUVRE_STRAIGHTANDLEVEL;	break;
				case 5:		ai.manoeuvre = MANOEUVRE_STRAIGHTDIVE;		break;
				case 6:		ai.manoeuvre = MANOEUVRE_REVERSETURN;		break;
				case 7:		ai.manoeuvre = MANOEUVRE_JINK;				break;
				case 8:		ai.manoeuvre = MANOEUVRE_BREAKTURN;			break;
				case 9:		ai.manoeuvre = MANOEUVRE_LAZYTURN;			break;
				case 10:	ai.manoeuvre = MANOEUVRE_BREAKLOW;			break;
				case 11:	ai.manoeuvre = MANOEUVRE_BREAKHIGH;			break;
				case 12:	ai.manoeuvre = MANOEUVRE_BREAK90;			break;
				case 13:	ai.manoeuvre = MANOEUVRE_HIGBARRELROLL;		break;
				case 14:	ai.manoeuvre = MANOEUVRE_UNBALANCEDFLIGHT;	break;
				case 15:	ai.manoeuvre = MANOEUVRE_ZOOM;				break;
				case 16:	ai.manoeuvre = MANOEUVRE_GAINSPEED;			break;
				case 17:	ai.manoeuvre = MANOEUVRE_STEEPDIVE;			break;
				case 18:	ai.manoeuvre = MANOEUVRE_CLIMBTURN;			break;
			}
		}			
	ai.desiredalt = OnTailCount;
}
 
void	MoveAirStruc::TrackBogey()
{
	AutoPreCombat ();
}

void	MoveAirStruc::TrackBandit()
{
	AutoPreCombat ();
}

void MoveAirStruc::AutoPreCombat ()
{
	if(!ai.unfriendly)
	{
		if(!Art_Int.AttackSpareInLeadersGroup(this))
			for(AirStrucPtr ld = FindFormpos0(); ld; ld = ld->fly.nextflight)
				for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
				{
					ac->movecode = AUTO_FOLLOWWP;
				}
	}
	

	if((!formpos) && ((fly.pModel->FrameCount & 0x1fff) == 0))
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


	AirStrucPtr lead = NULL;

	if(formpos)
	{
		if(leader)
			lead = Leader();
		else
			lead = fly.leadflight;
		if((lead) && (lead->movecode != AUTO_PRECOMBAT))
			lead = NULL;
	}

	if(lead)
	{
		AutoFollowWpWing(lead);
		if((ai.unfriendly) && (Distance3DSquared(&ai.unfriendly->World) < FP(ENGAGERANGE) * FP(ENGAGERANGE)))
		{
			AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
			if((!fly.numinsag) && (unf->fly.numinsag) && (unf->fly.expandedsag))
				SetUnfriendly(unf);
				
			Art_Int.SetEngage(this, *ai.unfriendly, MANOEUVRE_SELECT, ANGLES_0Deg, ANGLES_0Deg, false);
		}
	}
	else if(ai.unfriendly)
	{
		if(!TimeLeft())
		{
			InterceptandRange(FindCombatPos());
			if(PitchIntercept > Angles(CalcBestClimbPitch()))
	 			PitchIntercept = Angles(CalcBestClimbPitch());

			Bool level = AutoCalcPitch();
			level &= CalcHdgRoll();
			level &= CalcVelAlt(CalcMaxVelSL());
			CalcXYZVel ();
			
			if(level)
				if(Range > 300000)
					SetManoeuvreTime(FIVESECS100);
				else
					SetManoeuvreTime(SECS100);

			if(Range < COMBATRANGE)
				Art_Int.SetEngage(this, *ai.unfriendly, MANOEUVRE_SELECT, ANGLES_0Deg, ANGLES_0Deg, false);
			else if(Range > VISIBLERANGE)
				Art_Int.BreakOff(this);

		}
		NewPosition();
		SetFlightParams();
	}
	else
	{
		if(Art_Int.AttackSpareInLeadersGroup(this))
		{
			NewPosition();
			SetFlightParams();
		}
		else
		{
			Art_Int.BreakOff(this);
			AutoFollowWp();
		}
	}
}

COORDS3D*	AirStruc::FindCombatPos ()
{
	return(&ai.unfriendly->World);

}

Coords3D*	AirStruc::GetTakeOffPos(UniqueID takeoffID,Coords3D& despos)
{
	despos.X = despos.Y = despos.Z = 0;
	
	UniqueID homeid=ai.homebase->uniqueID.count;
	if (takeoffID==RunwaySBAND)
	{
		if (waypoint->target)
			if (	waypoint->target->uniqueID.count==homeid
				||	waypoint->target->SGT==homeid	)
			{
				despos=waypoint->target->World;
				despos.Y+=classtype->deckshunt;
				return &despos;
			}
	}
	ItemPtr to=NULL,lan=NULL;
	{
		{for (int i=RunwaySBAND;i!=RunwayEBAND;i++)
		{
			to=Persons2::ConvertPtrUID(UniqueID(i));
			breakif (to && to->SGT==homeid);
		}}
		{for (int i=RunwayEBAND;i!=BlokeBAND;i++)
		{
			lan=Persons2::ConvertPtrUID(UniqueID(i));
			breakif (lan && lan->SGT==homeid);
		}}
	}
	if (to && takeoffID==RunwaySBAND)
	{
		despos=to->World;
		despos.Y+=classtype->deckshunt;
		return &despos;
	}
	if (lan && takeoffID==RunwayEBAND)
	{
		despos=lan->World;
		despos.Y+=classtype->deckshunt;
		return &despos;
	}
	ItemPtr p=Persons2::ConvertPtrUID(takeoffID);
	if (p && p->SGT==homeid)
	{
		despos=p->World;
		despos.Y+=classtype->deckshunt;
		return &despos;
	}
	else
	{
		if((despos.X == 0) && (despos.Z == 0))
		{
			if(takeoffID == RunwaySBAND)
			{
				despos.X = ai.homebase->World.X;
				despos.Y = ai.homebase->World.Y + classtype->deckshunt;
				despos.Z = ai.homebase->World.Z - 25000;
			}
			else if(takeoffID == RunwayEBAND)
			{
				despos.X = ai.homebase->World.X;
				despos.Y = ai.homebase->World.Y + classtype->deckshunt;
				despos.Z = ai.homebase->World.Z + 25000;
			}
		}
		return(&despos);

	}

}

#if defined(BOB_LINUX)
struct AfgSlot { int valid; int pt; SLong x, z; SLong fx, fz; int held; int spawn; };
static AfgSlot afg_slots[65536];
static UWord afg_used[4096]; static int afg_nused = 0;
void bob_afg_mission_start() { memset(afg_slots, 0, sizeof(afg_slots)); afg_nused = 0; }
static AfgSlot& afg_take(int uid)
{
	AfgSlot& s = afg_slots[uid & 0xffff];
	if (!s.valid && afg_nused < 4096) afg_used[afg_nused++] = UWord(uid);
	return s;
}

static void afg_field(AirStruc* me, COORDS3D& p2, Float& fs, Float& fc)
{
	COORDS3D p1;
	me->GetTakeOffPos(UniqueID(RunwayEBAND), p1);
	me->GetTakeOffPos(UniqueID(RunwaySBAND), p2);
	FP ddx = FP(p1.X - p2.X), ddz = FP(p1.Z - p2.Z);
	FP dist = 1.0 / (sqrt(ddx * ddx + ddz * ddz) + 1e-6);
	fs = (p1.X - p2.X) * dist; fc = (p1.Z - p2.Z) * dist;
}
static bool afg_same_field(const AfgSlot& s, const COORDS3D& p2)
{
	Float dx = Float(s.fx - p2.X), dz = Float(s.fz - p2.Z);
	return s.valid && dx * dx + dz * dz < Float(100000) * Float(100000);
}
void bob_afg_note_takeoff_slot(AirStruc* me)
{
	if (!bob_afg_on() || me->fly.numinsag) return;
	COORDS3D p2; Float fs, fc; afg_field(me, p2, fs, fc);
	AfgSlot& s = afg_take(me->uniqueID.count);
	s.valid = 1; s.pt = me->classtype->planetext; s.x = me->World.X; s.z = me->World.Z; s.fx = p2.X; s.fz = p2.Z; s.held = 0; s.spawn = 1;
}
static const AfgSlot& afg_slot(AirStruc* me, const COORDS3D& p2, Float fs, Float fc)
{
	AfgSlot& mine = afg_slots[me->uniqueID.count & 0xffff];
	if (afg_same_field(mine, p2) && !mine.spawn) return mine;
	const int pt = me->classtype->planetext;
	SLong g = bob_afg_lat_cm(pt); if (g < 3000) g = 3000;
	for (int j = 0; j < 40; j++)
		for (int i = 0; i < 12; i++)
		{
			SLong right = 3000 + i * g, back = 6000 + j * bob_afg_row_cm(pt);
			SLong x = p2.X + SLong(Float(right) * fc - Float(back) * fs);
			SLong z = p2.Z + SLong(-Float(right) * fs - Float(back) * fc);
			bool ok = true;
			for (int n = 0; n < afg_nused && ok; n++)
			{
				int u = afg_used[n]; const AfgSlot& o = afg_slots[u];
				if (!o.valid || u == (me->uniqueID.count & 0xffff) || !afg_same_field(o, p2)) continue;
				Float dx = Float(o.x - x), dz = Float(o.z - z);
				Float need = Float((bob_afg_span_cm(pt) + bob_afg_span_cm(o.pt)) / 2 + 1200);
				if (dx * dx + dz * dz < need * need) ok = false;
			}
			if (ok)
			{
				afg_take(me->uniqueID.count);
				mine.valid = 1; mine.pt = pt; mine.x = x; mine.z = z; mine.fx = p2.X; mine.fz = p2.Z; mine.held = 0; mine.spawn = 0;
				return mine;
			}
		}
	afg_take(me->uniqueID.count);
	mine.valid = 1; mine.pt = pt; mine.x = p2.X; mine.z = p2.Z; mine.fx = p2.X; mine.fz = p2.Z; mine.spawn = 0;
	return mine;
}
static void afg_landing_point(AirStruc* me, TAKEOFFPOINT point, COORDS3D& out)
{
	COORDS3D p2; Float fs, fc; afg_field(me, p2, fs, fc);
	const AfgSlot& s = afg_slot(me, p2, fs, fc);
	SLong rmax = 25000, bmax = 0;
	for (int n = 0; n < afg_nused; n++)
	{
		const AfgSlot& o = afg_slots[afg_used[n]];
		if (!afg_same_field(o, p2)) continue;
		Float dx = Float(o.x - p2.X), dz = Float(o.z - p2.Z);
		SLong r = SLong(dx * fc - dz * fs) + bob_afg_span_cm(o.pt) / 2 + 3000, b = SLong(-(dx * fs + dz * fc));
		if (r > rmax) rmax = r;
		if (b > bmax) bmax = b;
	}
	bmax += 4000;
	Float dx = Float(s.x - p2.X), dz = Float(s.z - p2.Z);
	SLong sr = SLong(dx * fc - dz * fs), sb = SLong(-(dx * fs + dz * fc));
	const SLong lane = bob_afg_row_cm(s.pt) / 2;
	SLong right, back;
	switch (point)
	{
		case TP_TAXI2:			right = rmax; back = -10000; break;
		case TP_TAXI3:			right = rmax; back = sb + lane; break;
		case TP_SQUADRONTURN:	right = sr;   back = sb + lane; break;
		case TP_FLIGHTTURN:		right = sr;   back = sb + 1000; break;
		default:				right = sr;   back = sb;     break;
	}
	out.X = p2.X + SLong(Float(right) * fc - Float(back) * fs);
	out.Y = p2.Y;
	out.Z = p2.Z + SLong(-Float(right) * fs - Float(back) * fc);
}
static bool afg_ahead(AirStruc* me, SLong& v_ahead, Float& clear)
{
	if (!me->fly.pModel) return false;
	Float s, c; Math_Lib.high_sin_cos(me->hdg, s, c);
	const int pt = me->classtype->planetext;
	bool found = false; clear = 1e9;
	for (AirStrucPtr a = AirStrucPtr(mobileitem::GetACList()); a; a = AirStrucPtr(a->nextmobile))
	{
		if (a == me || !a->fly.pModel || !a->classtype) continue;
		if (a->World.Y - a->fly.pModel->GroundHeight > 300) continue;
		Float dx = Float(a->World.X - me->World.X), dz = Float(a->World.Z - me->World.Z);
		Float along = dx * s + dz * c, side = dx * c - dz * s;
		Float half = Float((bob_afg_span_cm(pt) + bob_afg_span_cm(a->classtype->planetext)) / 2);
		if (along <= 0 || along > half + 800 + 2500 || side > half + 800 || side < -(half + 800)) continue;
		Float cl = Float(sqrt(double(dx * dx + dz * dz))) - half;
		if (cl < clear) { clear = cl; v_ahead = a->vel_; found = true; }
	}
	return found;
}
static bool afg_hold(AirStruc* me, bool timeout = true)
{
	if (!me->fly.pModel) return false;
	Float s, c; Math_Lib.high_sin_cos(me->hdg, s, c);
	const int pt = me->classtype->planetext;
	AfgSlot& mine = afg_slots[me->uniqueID.count & 0xffff];
	if (timeout && mine.held > 60 * 100) return false;
	for (AirStrucPtr a = AirStrucPtr(mobileitem::GetACList()); a; a = AirStrucPtr(a->nextmobile))
	{
		if (a == me || !a->fly.pModel || !a->classtype) continue;
		if (a->World.Y - a->fly.pModel->GroundHeight > 300) continue;
		Float dx = Float(a->World.X - me->World.X), dz = Float(a->World.Z - me->World.Z);
		Float along = dx * s + dz * c, side = dx * c - dz * s;
		Float need = Float((bob_afg_span_cm(pt) + bob_afg_span_cm(a->classtype->planetext)) / 2 + 800);
		if (along <= 0 || along > need + 2500 || side > need || side < -need) continue;
		if (a->movecode == AUTO_LANDING && a->ai.ManStep >= 7 && a->ai.ManStep <= 12 && a->uniqueID.count > me->uniqueID.count)
		{
			Float as, ac; Math_Lib.high_sin_cos(a->hdg, as, ac);
			if (-(dx * as + dz * ac) > 0) continue;
		}
		mine.held += Timer_Code.FRAMETIME;
		return true;
	}
	mine.held = 0;
	return false;
}
#endif

Coords3D* AirStruc::GetTakeOffPoint(TAKEOFFPOINT point, Coords3D& despos)
{
#if defined(BOB_LINUX)
	if (bob_afg_on() && !fly.numinsag && movecode == AUTO_LANDING
		&& (point == TP_TAXI2 || point == TP_TAXI3 || point == TP_SQUADRONTURN || point == TP_FLIGHTTURN || point == TP_ACPARK))
	{
		afg_landing_point(this, point, despos);
		return &despos;
	}
#endif
	COORDS3D pos = {0,0,0};
	switch(point)
	{
		case TP_SQUADRONSTART:
		{
			GetTakeOffPos(UniqueID(RunwaySBAND), pos);
			break;
		}
		case TP_SQUADRONTOUCHDOWN:
		{
			COORDS3D p1, p2;
			GetTakeOffPos(UniqueID(RunwayEBAND), p1);
			GetTakeOffPos(UniqueID(RunwaySBAND), p2);
			FP dist = 1.0 / FP(Distance3D(&p1, &p2));
			FP sin = (p1.X - p2.X) * dist;
			FP cos = (p1.Z - p2.Z) * dist;
			FP desdist = 10000;
			pos.X = p2.X + desdist * sin;
			pos.Y = p2.Y;
			pos.Z = p2.Z + desdist * cos;
			break;
		}
		case TP_RUNWAYEND:
		{
			GetTakeOffPos(UniqueID(RunwayEBAND), pos);
			break;
		}
		case TP_TAXI1:
		{
			COORDS3D* found = GetTakeOffPos(UniqueID(UID_TAXI0), pos);
			if(!found->X)
			{
				COORDS3D p1, p2;
				GetTakeOffPos(UniqueID(RunwayEBAND), p1);
				GetTakeOffPos(UniqueID(RunwaySBAND), p2);
				FP dist = 1.0 / FP(Distance3D(&p1, &p2));
				FP sin = (p1.X - p2.X) * dist;
				FP cos = (p1.Z - p2.Z) * dist;
				FP dx = 25000;
				FP dz = 50000;
				pos.X = p2.X + dx * cos + dz * sin;
				pos.Z = p2.Z - dx * sin + dz * cos;
			}
			break;
		}
		case TP_TAXI2:
		{
			COORDS3D* found = GetTakeOffPos(UniqueID(UID_TAXI1), pos);
			if(!found->X)
			{
				COORDS3D p1, p2;
				GetTakeOffPos(UniqueID(RunwayEBAND), p1);
				GetTakeOffPos(UniqueID(RunwaySBAND), p2);
				FP dist = 1.0 / FP(Distance3D(&p1, &p2));
				FP sin = (p1.X - p2.X) * dist;
				FP cos = (p1.Z - p2.Z) * dist;
				FP dx = 25000;
				FP dz = 10000;
				pos.X = p2.X + dx * cos + dz * sin;
				pos.Z = p2.Z - dx * sin + dz * cos;
			}
			break;
		}
		case TP_TAXI3:
		{
			COORDS3D* found = GetTakeOffPos(UniqueID(UID_TAXI2), pos);
			if(!found->X)
			{
				COORDS3D p1, p2;
				GetTakeOffPos(UniqueID(RunwayEBAND), p1);
				GetTakeOffPos(UniqueID(RunwaySBAND), p2);
				FP dist = 1.0 / FP(Distance3D(&p1, &p2));
				FP sin = (p1.X - p2.X) * dist;
				FP cos = (p1.Z - p2.Z) * dist;
				FP dx = 25000;
				FP dz = -17500;
				pos.X = p2.X + dx * cos + dz * sin;
				pos.Z = p2.Z - dx * sin + dz * cos;
			}
			break;
		}
		case TP_SQUADRONTURN:
		{
			COORDS3D p1, p2;
			GetTakeOffPos(UniqueID(RunwayEBAND), p1);
			GetTakeOffPos(UniqueID(RunwaySBAND), p2);
			FP dist = 1.0 / FP(Distance3D(&p1, &p2));
			FP sin = (p1.X - p2.X) * dist;
			FP cos = (p1.Z - p2.Z) * dist;
			FP desdist = -17500;
			pos.X = p2.X + desdist * sin;
			pos.Y = p2.Y;
			pos.Z = p2.Z + desdist * cos;
			break;
		}
		case TP_FLIGHTTURN:
		{
			COORDS3D p1, p2;
			GetTakeOffPos(UniqueID(RunwayEBAND), p1);
			GetTakeOffPos(UniqueID(RunwaySBAND), p2);
			FP dist = 1.0 / FP(Distance3D(&p1, &p2));
			FP sin = (p1.X - p2.X) * dist;
			FP cos = (p1.Z - p2.Z) * dist;
			FP desdist = -3000;
			int flightnum = (formpos&InFormMAX);

			if(nationality == NAT_RAF)
				desdist -= flightnum * 4000;
			else
				desdist -= flightnum * 6000;
			pos.X = p2.X + desdist * sin;
			pos.Y = p2.Y;
			pos.Z = p2.Z + desdist * cos;
			break;
		}
		case TP_ACPARK:
		{
			COORDS3D p1, p2;
			GetTakeOffPos(UniqueID(RunwayEBAND), p1);
			GetTakeOffPos(UniqueID(RunwaySBAND), p2);
			FP dist = 1.0 / FP(Distance3D(&p1, &p2));
			FP sin = (p1.X - p2.X) * dist;
			FP cos = (p1.Z - p2.Z) * dist;
			FP dx = 0;
			FP dz = 0;
			int flightnum = (formpos&InFormMAX);
			int flightpos = position();
			
			if(nationality == NAT_RAF)
			{
				dz = -4000 * flightnum;
				if(flightnum == 1)	dx -= 3000;
				if(flightnum == 2)	dx -= 1500;
				if(flightnum == 3)	dx += 1500;

				if(flightpos == 1)	dx += 6000;
				if(flightpos == 2)	dx -= 6000;
			}

			if(nationality == NAT_LUF)
			{
				dz = -6000 * flightnum;
				dx += 1500 * flightnum;

				if(flightpos == 1)	dx += 4500;
				if(flightpos == 2)	dx -= 4500;
				if(flightpos == 3)	dx -= 9000;
			}

			if(classtype->aerobaticfactor == AEROBATIC_LOW)
			{
				dz = -5000 * flightnum;

				if(flightpos == 1)	dx =  5000;
				if(flightpos == 2)	dx = -5000;
				if(flightpos == 3)	dx =  10000;
				if(flightpos == 4)	dx = -10000;
			}

			pos.X = p2.X + dx * cos + dz * sin;
			pos.Y = p2.Y;
			pos.Z = p2.Z - dx * sin + dz * cos;
			break;
		}
		case TP_BOWSER1:
		case TP_BOWSER2:
		case TP_BOWSER3:
		case TP_BOWSER4:
		{
			COORDS3D p1, p2;
			GetTakeOffPos(UniqueID(RunwayEBAND), p1);
			GetTakeOffPos(UniqueID(RunwaySBAND), p2);
			FP dist = 1.0 / FP(Distance3D(&p1, &p2));
			FP sin = (p1.X - p2.X) * dist;
			FP cos = (p1.Z - p2.Z) * dist;
			FP dx = 0;
			FP dz = -6000;
			if(nationality == NAT_RAF)
			{
				if(point == TP_BOWSER1)	{	dx = 4500;	dz = -11000;	}
				if(point == TP_BOWSER2)	{	dx = -4500;	dz = -9000;		}
				if(point == TP_BOWSER3)	{	dx = -6000;	dz = -3000;		}
				if(point == TP_BOWSER4)	{	dx = 3000;	dz = -1000;		}
			}
			if(nationality == NAT_LUF)
			{
				if(point == TP_BOWSER1)	{	dx = -4500;	dz = -9000;		}
				if(point == TP_BOWSER2)	{	dx = 4500;	dz = -9000;		}
				if(point == TP_BOWSER3)	{	dx = 3000;	dz = -3000;		}
				if(point == TP_BOWSER4)	{	dx = -6000;	dz = -3000;		}
			}
			pos.X = p2.X + dx * cos + dz * sin;
			pos.Y = p2.Y;
			pos.Z = p2.Z - dx * sin + dz * cos;
			break;
		}
	}

	if(ai.homebase->World.Y == 0)
	{
		Grid_Base* cornerAlt = (Grid_Base*) Grid_Base::gridfiles[Grid_Base::GF_CORNERALT].getdata();
		ai.homebase->World.Y = cornerAlt->getWorld(ai.homebase->World.X, ai.homebase->World.Z);
	}
	pos.Y = ai.homebase->World.Y + classtype->deckshunt;
	despos = pos;
	return &despos;
}

AirStrucPtr flight_ctl::leadelt()
{
	if ((originalformpos&InWingMAX)!=2)
		assert(AirStrucPtr(int(this)-int(&AirStrucPtr(NULL)->fly))->position()==2);
	AirStrucPtr scan=leadflight;
	while (scan && &scan->fly.nextflight->fly!=this)
		scan=scan->fly.nextflight;
	return scan;
}

void MoveAirStruc::AutoWait4Time()
{
	if(timeofday >= waypoint->ETA)
	{
		movecode = AUTO_TAKEOFF;
		WayPointPtr w = waypoint;
		if(w->skipunder == UID_NULL)
			w = w->next;
		else
		{
			while((w->wpname != WPNAME_BombRendezvous) && (w->wpname != WPNAME_EscRendezvous))
				w = w->next;
			if(ai.submethod & ai_info::SM_RETURN_ESCORT)
				while(w->wpname != WPNAME_EscDisperse)
					w = w->next;
			else
				if((formation & FORMTYPE_COURSESEL) > FTC_RAF)
					while(w->wpname != WPNAME_EscRendezvous)
						w = w->next;
		}
		waypoint = w;
	}
}

void MoveAirStruc::AutoTakeOff ()
{

	AircraftAnimData*		acanim  = NULL;
	SimpleAircraftAnimData*	saganim = NULL;
	if(fly.numinsag)
		saganim = (SimpleAircraftAnimData*)Anim;
	else
		acanim = (AircraftAnimData*)Anim;

	switch(ai.ManStep)
	{
		case PHASE0:
		{
#if defined(BOB_LINUX)
			bob_afg_note_takeoff_slot(this);
#endif
			vel_  = 0;
			vel_x = 0;
			vel_y = 0;
			vel_z = 0;

			if(classtype->aerobaticfactor == AEROBATIC_LOW)
			{
				SLong rpm = classtype->maxrpm / 2;
				if(acanim)
					acanim->acrpm = rpm;
				else if(saganim)
					saganim->acrpm = rpm;
			}
			SetManoeuvreTime(1000);
			ai.ManStep = PHASE1;

			if(formpos == 0)
			{
				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_SURFACEWINDREQUEST, MSG_WIND_REQUEST, *this, NULL, *this));

				if(Save_Data.flightdifficulty [FD_WINDEFFECTS])
				{
					if(Save_Data.flightdifficulty [FD_WINDGUSTS])
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_CALLEE_SURFACEWIND_BEARINGNO_SPEED_GUSTS, MSG_WIND_LOW_REPORT, VOICE_TOWER, NULL, *this));
					else
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_CALLEE_SURFACEWIND_BEARINGNO_SPEED, MSG_WIND_LOW_REPORT, VOICE_TOWER, NULL, *this));

					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_ALTWINDREQUEST, MSG_WIND_REQUEST, *this, NULL, *this));
					if(Save_Data.flightdifficulty [FD_WINDGUSTS])
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_CALLEE_ALTWIND_BEARINGNO_SPEED_GUSTS, MSG_WIND_HIGH_REPORT, VOICE_TOWER, NULL, *this));
					else
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_CALLEE_ALTWIND_BEARINGNO_SPEED, MSG_WIND_HIGH_REPORT, VOICE_TOWER, NULL, *this));
				}
				else
					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_NOWIND, MSG_STATUSRESPONSE_DELAY_LP_RPT, VOICE_TOWER, NULL, *this));
			}
		}

		case PHASE1:
		{
			if(manoeuvretime < 200)	
			{
				SLong rpm = (classtype->maxrpm * (200 - manoeuvretime)) / 200;
				if((acanim) && (acanim->acrpm < rpm))
					acanim->acrpm = rpm;
				else if((saganim) && (saganim->acrpm < rpm))
					saganim->acrpm = rpm;
			}

			if(!TimeLeft())
			{
				ai.ManStep = PHASE2;
				Trans_Obj.LaunchEngineStartup((mobileitem*)this, *currworld);
				SWord takeofftime = 0;
				if(!fly.numinsag)
				{
					bool foundme = false;
					AirStrucPtr nf = FindFormpos0();
					if(nf == Persons2::PlayerSeenAC)
						nf = Persons2::PlayerGhostAC;
					AirStrucPtr f = nf;
					AirStrucPtr me = this;
					if(me == Persons2::PlayerSeenAC)
						me = Persons2::PlayerGhostAC;
					while(!foundme)
					{
						if(f == me)
							foundme = true;
						else
						{
							if(f->follower)
								f = f->Follower();
							else
							{
								nf = nf->fly.nextflight;
								f = nf;
							}
							takeofftime++;
						}
					}
				}

#if defined(BOB_LINUX)
				if (bob_afg_on() && !fly.numinsag)
					takeofftime = (formpos & InFormMAX) * (bob_afg_rowdelay_cs(classtype->planetext) / 50) + position();
#endif
				SetManoeuvreTime(takeofftime * 50);
			}
			break;
		}

		case PHASE2:
		{
#if defined(BOB_LINUX)
			if(!TimeLeft() && !(bob_afg_on() && !fly.numinsag && afg_hold(this, false)))
				ai.ManStep = PHASE3;
			break;
#endif
			if(!TimeLeft())
				ai.ManStep = PHASE3;
			break;
		}

		case PHASE3:
		{
#if defined(BOB_LINUX)
			if (bob_afg_on() && !fly.numinsag && vel_ < 150000 && afg_hold(this, false))
			{
				vel_ = 0; vel_x = vel_y = vel_z = 0;
				break;
			}
#endif
			SLong takeoffvel = 1.25 * classtype->landingspeed;
			SLong Accel = CalcAccel(takeoffvel);
			AddAccel2Vel(Accel);
			FP velfract = vel_;
			velfract /= takeoffvel;
			if((velfract > 0.5) && (velfract < 0.75))
			{
				FP newpitch = (4.0 * (0.75 - velfract) * FP(SWord(ANGLES_0Deg + classtype->deckangle)));
				pitch = Angles(SWord(newpitch));
			}
			Float sin, cos;
			Math_Lib.high_sin_cos(hdg, sin, cos);
			vel_x = vel_ * sin;
			vel_y = 0;
			vel_z = vel_ * cos;
			NewPosition(false);
			if(velfract >= 1)
				ai.ManStep = PHASE4;
			break;
		}

		case PHASE4:
		{
			CalcVelAlt();
			Float deltapitch = FP(SWord(ANGLES_0Deg + classtype->deckangle)) * TimerCode::FRAMETIME * (0.5 / 200);
			pitch += Angles(SWord(deltapitch));
			Float factor = FP(SWord(pitch));
			factor /= FP(SWord(ANGLES_0Deg + classtype->deckangle));
			factor = 2 * factor - 1;
			if(factor < 0) factor = 0;
			Float fpitch = factor * SWord(ANGLES_0Deg + classtype->deckangle);
			Float sinh, cosh, sinp, cosp;
			Math_Lib.high_sin_cos(Angles(SWord(fpitch)), sinp, cosp);
			Math_Lib.high_sin_cos(hdg, sinh, cosh);
			Float velhori = vel_ * cosp;

			SLong wx, wy, wz;
			MissManCampSky().GetWind(World.Y, wx, wy, wz);

			vel_x = velhori * sinh + FP(wx) * factor;
			vel_y = vel_    * sinp + FP(wy) * factor;
			vel_z = velhori * cosh + FP(wz) * factor;

			NewPosition(false);

			if(SWord(pitch) > SWord(ANGLES_0Deg + classtype->deckangle))
			{
				ai.ManStep = PHASE5;
				SetManoeuvreTime(1000);
			}
			break;
		}

		case PHASE5:
		{
			FP despitch = FP(vel_ - classtype->minvel) / FP(CalcBestClimbSpeed() - classtype->minvel);
			despitch *= FP(CalcBestClimbPitch());
			if(SWord(pitch) > despitch)
				pitch -= 18 * Timer_Code.FRAMETIME;
			if(SWord(pitch) < despitch)
				pitch += 18 * Timer_Code.FRAMETIME;

			CalcVelAlt();
			CalcXYZVel();
			NewPosition();

			SWord delta = TimerCode::FRAMETIME / 2;

			PMODEL pModel = fly.pModel;

			if((pModel->Type != AT_JU87B) && (acanim))
			{
				SWord leftleg  = acanim->acleglowerl;
				SWord rightleg = acanim->acleglowerr;

				leftleg  += delta;
				rightleg += delta;
				if(position() & 0x01)
					leftleg  += delta;
				else
					rightleg += delta;

				MODMAXMIN(leftleg, 0, 255);
				MODMAXMIN(rightleg, 0, 255);

				acanim->acleglowerl = leftleg;
				acanim->acleglowerr = rightleg;
			}

			if((acanim) && ((pModel->Type == AT_SPITFIRE) || (pModel->Type == AT_HURRICANE) || (pModel->Type == AT_JU87B)))
			{
				SWord canopy = acanim->accanopy;
				canopy -= 2 * delta;
				MODMAXMIN(canopy, 0, 255);
				acanim->accanopy = canopy;
			}

			if(!TimeLeft())
			{
				ai.ManStep = PHASE6;
				SetManoeuvreTime(6000);
				if(!formpos)
				{
					AirStrucPtr buddy = FindBuddy();
					if((buddy) && (waypoint))
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_WARNNEWWAYPOINT, MSG_WARN_HEADING, *this, waypoint, buddy));
				}

				for(PAERODEVICE pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				{
					pDevice->ReqVal       = 0;
					pDevice->Attractor    = 0;
					pDevice->OldAttractor = 0;
					pDevice->Val          = 0;
				}
				
				if(acanim)
				{
					acanim->accanopy = 0;
					acanim->acleglowerl = 255;
					acanim->acleglowerr = 255;
				}
			}
			break;
		}

		case PHASE6:
		{
			int temptime = manoeuvretime;
			manoeuvretime = 0;
			AirStrucPtr lead = FindLeadCandidate();
			if((lead) && (lead->FindFormpos0() == FindFormpos0()))
				AutoFollowWpWing(lead);
			else
			{
				AutoFollowWp();
				if(vel_ > 0.9 * classtype->bestclimbvel)
					vel_ = 0.9 * classtype->bestclimbvel;
			}
			manoeuvretime = temptime;
			SWord wroll = SWord(roll);
			MODLIMIT(wroll, ANGLES_30Deg);
			roll = Angles(wroll);
			
			if(!TimeLeft())
			{
				movecode = AUTO_FOLLOWWP;
				information = IF_OUT_POS;
				ai.ManStep = 0;
				manoeuvretime = 0;
			}
		}
	}
	SetFlightParams();
}
	
	


void formationitem::WaitToTaxi ()
{
	movecode=AutoMoveCodeTypeSelect(GR_TruckMoveCode);
}
void formationitem::AutoTaxi ()
{
	if (leader && leader->waypoint==waypoint)
	{
	 	vel_x=leader->vel_x;
	 	vel_z=leader->vel_z;
	 	vel_=leader->vel_;
		hdg=leader->hdg;
		pitch=leader->pitch;
		roll=leader->roll;
		vel_y=contourlist->GetVVel(this);
		NewPosition ();
	}
	else
	{

		if (	roll != ANGLES_0Deg
			||	!TimeLeft()	
			)
		{
			Coords3D p=*FindDesPos ();
				p.Y=World.Y;
			InterceptandRange (&p);

			roll=ANGLES_0Deg;

			SLong	reqvel;
			if (waypoint && waypoint->_vel)
		 		reqvel =  waypoint->_vel;
			else
				reqvel =  classtype->cruisevel;

			if (AbsAngle(hdg-HdgIntercept)>ANGLES_30Deg)
			{
				reqvel*=ANGLES_180Deg-AbsAngle(hdg-HdgIntercept);
				reqvel/=ANGLES_180Deg;
			}
			Bool	level=CalcVelSub (reqvel);
					level&=CalcHdgRollFlat ();
			pitch=ANGLES_0Deg;

			CalcXYZVel ();

			if (vel_==0)	vel_=1;

			SLong	rangetime=(Range*10000.0)/vel_;
			if (	Range<desposrange
				||	rangetime<=Timer_Code.FRAMETIME*4
				)
			{
				ExecuteWayPointAction ();
			}
			else
			{
				rangetime -=600;
				if (rangetime>30*100)
					rangetime=30*100;
				if (	level
					&&	rangetime>0)
					SetManoeuvreTime(rangetime);
			}
		}
		vel_y=contourlist->GetVVel(this);
		NewPosition ();
	}
}
void formationitem::AutoTaxiCornerUpTo()
{
	if (leader)
	{
		NewPosition ();
		Coords3D p=*FindDesPos ();
		InterceptandRange (&p);
		if ((HdgIntercept-hdg)+ANGLES_90Deg<ANGLES_0Deg)
		{
			NextWayPoint();
			movecode=GROUND_CORNERTURN;
			ANGLESInst	leadhdgbackup=leader->hdg;
			leader->hdg=ANGLES_0Deg;
			GetFollower_xyz(formation,leader);
			leader->hdg=leadhdgbackup;
			despos.X-=leader->World.X;
			float	leadturncircle=vel_/(+classtype->turnpercs*(0.00009589*VEL_1MS/METRES01));
			if ((leader->hdg-hdg)>ANGLES_0Deg)
			{
				leadturncircle=vel_*(leadturncircle-despos.X)/leadturncircle;
			}
			else
			{
				leadturncircle=vel_*(leadturncircle+despos.X)/leadturncircle;
			}
			if (leadturncircle<0)
				leadturncircle=0;
			vel_=leadturncircle;
		}
	}
	else
	{
		AutoTaxi();
		movecode=GROUND_TAXI;
	}
}

void formationitem::AutoTaxiCornerTurn()
{
	CalcXYZVel ();
	NewPosition ();
	ANGLES a;
	if (!leader)
	{
		Coords3D p=*FindDesPos ();
		p.Y=World.Y;
		InterceptandRange (&p);
		a=HdgIntercept-hdg;
	}
	else
		a=leader->hdg-hdg;
	int absdelta=Math_Lib.AbsSign(a);
	int maxturn=Timer_Code.FRAMETIME*ANGLES(classtype->turnpercs)/100;
	if (absdelta<maxturn)
	{
		hdg=hdg+a;
		movecode=GROUND_TAXI;
	}
	else
	{
		if (a>ANGLES_0Deg)
			hdg=Angles(hdg+maxturn);
		else
			hdg=Angles(hdg-maxturn);
	}
}
ContourList *  ContourList::allocatedlist=NULL;

void	ContourList::FreeList()
{
	ContourList	*list,*next;
	list=allocatedlist;
	allocatedlist=NULL;
	while(list)
	{
		next=list->allocatednext;
		delete list;
		list=next;
	}
}

SLong	ContourList::GetVVel(FormationItemPtr	it)
{
	return 0;
}

bool	MoveAirStruc::AssignFuelTruck()
{
	bool gotany=false;
	UniqueID home=ai.homebase->uniqueID.count;
	FormationItemPtr assignedtruck=NULL;
	for (int u=RefuellerBAND;u<RefuellerBANDEND;u++)
	{
		FormationItemPtr t=Persons2::ConvertPtrUID(UniqueID(u));
#if defined(BOB_LINUX)
		if (t && t->Status.size<FORMATIONSIZE) continue;
#endif
		if (t)
			if (t->SGT==home)
				if (t->Status.deadtime)
					gotany=true;
				else
					if (t->movecode!=AUTO_NOPPILOT)
						gotany=true;
					else
					{
						assignedtruck=t;
		break;
					}
	}
	if (assignedtruck==NULL)
		return (!gotany);
	else
	{
		assignedtruck->movecode=GROUND_TAXI;
		WayPointPtr wp=assignedtruck->waypoint;
		FormationType* ft=&TakeOff_RefuelSpots.formationtype;
		for (int formpos=0;wp;wp=wp->next)
			if (wp->action==wpcheckfordamage)
			{
				COORDS3D*	dp=ft?Formation_xyz(hdg,ft,formpos++):NULL;
				if (!dp) continue;
				wp->target=this;
				wp->World=*dp;
			}
		return true;
	}

}
void	MoveAirStruc::AutoLanding()
{
	const int flightpos = position();
	int ApproachRad = 50000;
	SWord ApproachAng	= (SWord)ANGLES_30Deg;

	SWord ApproachZone= (SWord)ANGLES_2_5Deg;
	
	int OrbitRadius = 150000 + (formpos & 0xf0) * 100;		
	int	OrbitAlt	= 30000  + (formpos & 0x0f) * 750;

	if(classtype->aerobaticfactor == AEROBATIC_LOW)
	{
		ApproachRad *= 2;
		OrbitRadius *= 2;
		OrbitAlt    *= 2;
	}

	const SWord dang = (ANGLES_90Deg * Timer_Code.FRAMETIME) / 100;

#ifdef PRINT_LANDING_DATA	
	PrintVar(30, 3 + flightpos, "Phase %.0f ", (FP)ai.ManStep);
	PrintVar(40, 3 + flightpos, "Alt %.1f ", (FP)((World.Y - ai.homebase->World.Y) * 0.01));
	PrintVar(50, 3 + flightpos, "Vel %.1f ", (FP)(vel * 0.1));
	PrintVar(60, 3 + flightpos, "Pitch %.1f ", (FP)(pitch / 182.04));
	PrintVar(70, 3 + flightpos, "Hdg %.1f ", (FP)(hdg / 182.04));
#endif

#if defined(BOB_LINUX)
	if (bob_afg_on() && !fly.numinsag && ai.ManStep >= 7 && ai.ManStep <= 12 && afg_hold(this))
	{
		vel_x = vel_y = vel_z = 0;
		SetFlightParams();
		return;
	}
#endif
	switch(ai.ManStep)
	{
		case 0:
		{
			COORDS3D runway0;
			GetTakeOffPoint(TP_SQUADRONSTART, runway0);
			despos   = runway0;
			despos.Y = World.Y;
			InterceptandRange(&despos);

			{
				AutoOrbit(despos, OrbitRadius);
				
				SLong DeltaAlt = World.Y - runway0.Y;
				if(DeltaAlt > OrbitAlt + 1000)		{PitchIntercept = ANGLES_10Deg; PitchIntercept = -PitchIntercept;}
				else if(DeltaAlt < OrbitAlt - 1000)	 PitchIntercept = ANGLES_10Deg;
				else								 PitchIntercept = ANGLES_0Deg;

				AutoCalcPitch();
				SLong OrbitVel = (2 * classtype->landingspeed);
				if(		(classtype->aerobaticfactor != AEROBATIC_LOW)
					||	(Distance3DSquared(&Persons2::PlayerGhostAC->World) < FP(METRES2000) * FP(METRES2000))	)
					if(CalcVelAlt(OrbitVel))
						if((PitchIntercept == ANGLES_0Deg) && (pitch == ANGLES_0Deg))
							ai.ManStep = 1;
				
				CalcXYZVel();
				NewPosition ();
				SetFlightParams ();
			}
			break;
		}

		case 1:
		{
			COORDS3D runway0, runway1;
			GetTakeOffPoint(TP_SQUADRONSTART, runway0);
			GetTakeOffPoint(TP_RUNWAYEND, runway1);

			despos   = runway0;
			despos.Y = World.Y;

			AutoOrbit(despos, OrbitRadius);
				
			CalcXYZVel();
			NewPosition ();
			SetFlightParams ();

			InterceptandRange(&runway0, &runway1);
			SWord RunwayHdg = HdgIntercept;
			InterceptandRange(&runway0);
			SWord HdgError = (SWord)HdgIntercept - RunwayHdg - ApproachAng;
			if((HdgError > -ApproachZone) && (HdgError < ApproachZone))
			{
#if defined(BOB_LINUX)
				if(!AnyoneInPhaseN(2) && !(bob_afg_on() && !fly.numinsag && (AnyoneInPhaseN(3) || AnyoneInPhaseN(4) || AnyoneInPhaseN(5))))
#else
				if(!AnyoneInPhaseN(2))
#endif
				{
					ai.ManStep = 2;

					if(fly.numinsag)
						SetManoeuvreTime(3000);
					else if(classtype->aerobaticfactor == AEROBATIC_LOW)
						SetManoeuvreTime(512);
					else	
						SetManoeuvreTime(256);
				}
			}
			break;
		}

		case 2:
		case 3:
		{
			if(ai.ManStep == 2)
			{
				if(!fly.numinsag)
				{
					AircraftAnimData* adptr = (AircraftAnimData*)Anim;
					if((fly.pModel->Type == AT_SPITFIRE) || (fly.pModel->Type == AT_HURRICANE) || (fly.pModel->Type == AT_JU87B))
						{
							SWord temp = 256 - manoeuvretime;
							MODMAXMIN(temp, 0, 255);
							adptr->accanopy = temp;
						}

					if(fly.pModel->Type != AT_JU87B)
					{
						SWord temp = adptr->acleglowerl - Timer_Code.FRAMETIME;
						MODMAXMIN(temp, adptr->LEFTWHEEL, 255);
						adptr->acleglowerl = temp;
						temp = adptr->acleglowerr - Timer_Code.FRAMETIME;
						MODMAXMIN(temp, adptr->RIGHTWHEEL, 255);
						adptr->acleglowerr = temp;
					}
				}
				if(!TimeLeft())
				{
					ai.ManStep = 3;
					SetManoeuvreTime(256);
				}
			}
			else if((!fly.numinsag) && (TimeLeft()))
			{
				AircraftAnimData* adptr = (AircraftAnimData*)Anim;
				adptr->acflaps = -127 + manoeuvretime / 2;
			}

			COORDS3D runway0, runway1;
			GetTakeOffPoint(TP_SQUADRONTOUCHDOWN, runway0);
			GetTakeOffPoint(TP_RUNWAYEND, runway1);

			InterceptandRange(&runway0, &runway1);
			SWord RunwayHdg = HdgIntercept;

			runway0.Y = fly.pModel->GroundHeight;
			InterceptandRange(&runway0);
			AutoCalcPitch();

			COORDS3D delta;
			delta.X = runway0.X - World.X;
			delta.Y = runway0.Y - World.Y;
			delta.Z = runway0.Z - World.Z;
			RotateToHdg(delta, delta, Angles(RunwayHdg));
			SWord dhdg = SWord(hdg) - RunwayHdg;
			Float sin, cos;
			Math_Lib.high_sin_cos(Angles(dhdg), sin, cos);
			SLong rad = delta.X / (1 - cos);

			SWord desroll = -Math_Lib.arctan((vel_ / 10000) * (vel_ / 10000), (FP)(GRAVITY * rad));
			MODLIMIT(desroll, ANGLES_90Deg);
			if((desroll > 0) && (desroll < ANGLES_5Deg))
				desroll = ANGLES_5Deg;
			if((desroll < 0) && (desroll > 0 - ANGLES_5Deg))
				desroll = 0 - ANGLES_5Deg;
			SimpleMoveToRoll(desroll);
			hdg += CalcHdg();

			if(vel_ > classtype->landingspeed)
				AddAccel2Vel(-1000);
			CalcXYZVel();
			NewPosition ();
			SetFlightParams ();

			SWord HdgError = SWord(hdg) - RunwayHdg;
			if(HdgError < 0) HdgError = -HdgError;
			if(HdgError < ANGLES_HalfDeg)
			{
				hdg = (Angles)RunwayHdg;
				ai.ManStep = 4;
			}
			break;
		}
	
		case 4:
		{
			if(vel_ > classtype->landingspeed)
				AddAccel2Vel(-1000);

			COORDS3D runway0;
			GetTakeOffPoint(TP_SQUADRONTOUCHDOWN, runway0);
			InterceptandRange(&runway0);
			runway0.Y = fly.pModel->GroundHeight + 750;
			AutoCalcPitch();

			COORDS3D GlobDelta, LocDelta;
			
			GlobDelta.X = runway0.X - World.X;
			GlobDelta.Y = runway0.Y - World.Y;
			GlobDelta.Z = runway0.Z - World.Z;

			RotateToHdg(GlobDelta, LocDelta, hdg);

			{
				CalcHdgRoll();
				SLong desroll = 4 * LocDelta.X;

				MODLIMIT(desroll, ANGLES_45Deg);
				SimpleMoveToRoll((SWord)desroll);
				SWord VelHdg = (SWord)hdg + (2 * (SWord)roll) / 10;

				SLong despitch = (LocDelta.Y * ANGLES_FRACT) / Range;
				MODLIMIT(despitch, ANGLES_15Deg);
				PitchIntercept = (Angles)despitch;
				AutoCalcPitch();

				Float SinPitch, CosPitch, SinHdg, CosHdg;;
				Math_Lib.high_sin_cos (pitch,  SinPitch, CosPitch);
				Math_Lib.high_sin_cos ((Angles)VelHdg,  SinHdg, CosHdg);

				vel_y			= vel_ * SinPitch;
				SLong velhori	= vel_ * CosPitch;
				vel_x			= velhori * SinHdg;
				vel_z			= velhori * CosHdg;
				if((this != Persons2::PlayerSeenAC) && (this != Persons2::PlayerGhostAC))
					fly.rudder  = -3 * (SWord)roll;
			}

			NewPosition ();
			SetFlightParams ();

			int TimeToLevelOut = -(SWord)pitch / 10;
			int HeightLoss = -TimeToLevelOut * vel_y / 20000;
			HeightLoss = HeightLoss * 11 / 10;
			
			if(-LocDelta.Y < HeightLoss + 250)
				ai.ManStep = 5;
		
			break;
		}
	
		case 5:
		{

			PitchIntercept = ANGLES_10Deg;
			if(pitch < PitchIntercept)
				pitch += 10 * Timer_Code.FRAMETIME;
			fly.cpitch = pitch;
			if(vel_ > 3 * classtype->landingspeed / 4)
				AddAccel2Vel(-1000);
			CalcXYZVel();

			if(SWord(pitch) > ANGLES_0Deg)
			{
				if(World.Y > fly.pModel->GroundHeight + classtype->deckshunt)
					vel_y = -10000;
				else
				{					
					vel_y = 0;
					World.Y = fly.pModel->GroundHeight + classtype->deckshunt;

						ai.ManStep = 6;
					SetManoeuvreTime(1500);
		
					if(this == Persons2::PlayerSeenAC)
						Art_Int.exittimer = 1000;

					if(!fly.numinsag)
					{
						AircraftAnimData* adptr = (AircraftAnimData*)Anim;
						if((classtype->visible != JU87) && ((adptr->acleglowerl != 0) || (adptr->acleglowerr != 0)))
						{
							movecode = AUTO_CRASHONEWHEEL;
							ai.ManStep = PHASE0;
						}
						else if((adptr->LEFTWINGIN > BS_DAMLV2) || (adptr->RIGHTWINGIN > BS_DAMLV2))
						{
							SWord rnd = Math_Lib.rnd(4);
							if(rnd == 0)
							{
								movecode = AUTO_CRASHNOSE;
								ai.ManStep = 0;
							}
							else if(rnd == 1)
							{
								movecode = AUTO_CRASHFLIP;
								ai.ManStep = 0;
							}
						}
					}
				}
			}
			NewPosition ();
			SetFlightParams ();
			break;
		}

		case 6:
		{
			if(pitch > classtype->deckangle)
			{
				pitch -= 10 * Timer_Code.FRAMETIME;
				if(pitch < classtype->deckangle) pitch = classtype->deckangle;
			}
			if(pitch < classtype->deckangle)
			{
				pitch += 10 * Timer_Code.FRAMETIME;
				if(pitch > classtype->deckangle) pitch = classtype->deckangle;
			}


			FP desvel = manoeuvretime / 1500.0;
			if(!fly.numinsag)
			{
				AircraftAnimData* adptr = (AircraftAnimData*)Anim;
				if(adptr->ENGINELEFT < BS_DAMLV2)
					adptr->acrpm = classtype->maxrpm * desvel + classtype->minrpm * (1.0 - desvel);
			}
			desvel = classtype->landingspeed * desvel + 100000 * (1.0 - desvel);
			vel_ = desvel;
#if defined(BOB_LINUX)
			if (bob_afg_on() && !fly.numinsag)
			{
				SLong va = 0; Float cl = 0;
				if (afg_ahead(this, va, cl))
				{
					if (cl < 800)				vel_ = 100;
					else if (cl < 2000 && vel_ > va)	vel_ = va > 100 ? va : 100;
				}
			}
#endif

			CalcXYZVel();
			vel_y = 0;

			int oldgroundalt = 0;
			if(!fly.numinsag)
				oldgroundalt = fly.pModel->GroundHeight;

			NewPosition (false);
				if(!fly.numinsag)
				{
					World.Y = fly.pModel->GroundHeight + classtype->deckshunt;
					FP deltapitch = FP(fly.pModel->GroundHeight - oldgroundalt) * 10430.9 * 10000.0 / FP(vel_ * Timer_Code.FRAMETIME);
					PitchIntercept = classtype->deckangle + Angles(SWord(deltapitch));
					AutoCalcPitch();
				}

			SetFlightParams ();

			if(!TimeLeft())
				ai.ManStep = 7;

			break;
		}

		case 7:
		case 8:
		case 9:
		case 10:
		{
			if(ai.ManStep == 7)
				GetTakeOffPoint(TP_TAXI1, despos);
			else if(ai.ManStep == 8)
				GetTakeOffPoint(TP_TAXI2, despos);
			else if(ai.ManStep == 9)
				GetTakeOffPoint(TP_TAXI3, despos);
			else if(ai.ManStep == 10)
				GetTakeOffPoint(TP_SQUADRONTURN, despos);

			despos.Y = fly.pModel->GroundHeight + classtype->deckshunt;
			InterceptandRange(&despos);

			SWord deltahdg = HdgIntercept - hdg;
			if(deltahdg > dang)			{	hdg += dang;		fly.rudder =  32767;	}
			else if(-deltahdg > dang)	{	hdg -= dang;		fly.rudder = -32767;	}
			else						{	hdg = HdgIntercept;	fly.rudder = 0;			}

#if defined(BOB_LINUX)
			if (bob_afg_on() && !fly.numinsag && vel_ < 100000)
			{	vel_ += 2000; if (vel_ > 100000) vel_ = 100000; }
#endif
			CalcXYZVel();
			vel_y = 0;

			int oldgroundalt = 0;
			if(!fly.numinsag)
				oldgroundalt = fly.pModel->GroundHeight;

			NewPosition (false);
			if(!fly.numinsag)
			{
				World.Y = despos.Y;
				FP deltapitch = FP(fly.pModel->GroundHeight - oldgroundalt) * 10430.9 * 10000.0 / FP(vel_ * Timer_Code.FRAMETIME);
				PitchIntercept = classtype->deckangle + Angles(SWord(deltapitch));
				AutoCalcPitch();
			}

			SetFlightParams ();

			if(Range < METRES10)
			{
				if(ai.ManStep == 10)
					ai.ManStep = 11;
				if(ai.ManStep == 9)
					ai.ManStep = 10;
				else if(ai.ManStep == 8)
					ai.ManStep = 9;
				else if(ai.ManStep == 7)
					ai.ManStep = 8;
			}

			break;
		}

		case 11:
		{
			GetTakeOffPoint(TP_FLIGHTTURN, despos);
			despos.Y = fly.pModel->GroundHeight + classtype->deckshunt;
			World.Y = despos.Y;
			InterceptandRange(&despos);

			SWord deltahdg = HdgIntercept - hdg;
			if(deltahdg > dang)			{	hdg += dang;		fly.rudder =  32767;	}
			else if(-deltahdg > dang)	{	hdg -= dang;		fly.rudder = -32767;	}
			else						{	hdg = HdgIntercept;	fly.rudder = 0;			}

			if(vel_ > 50000)
				AddAccel2Vel(-2500);
			if(Range < 500)
			{
				vel_ = 100 * Range;
				if(Range < 100)
					ai.ManStep = 12;
			}

			CalcXYZVel();
			vel_y = 0;
			NewPosition (false);
			SetFlightParams ();
			break;
		}

		case 12:
		{
			GetTakeOffPoint(TP_ACPARK, despos);
			despos.Y = fly.pModel->GroundHeight + classtype->deckshunt;
			World.Y = despos.Y;
			InterceptandRange(&despos);

			SWord deltahdg = HdgIntercept - hdg;
			if(deltahdg > dang)			{	hdg += dang;		fly.rudder =  32767;	}
			else if(-deltahdg > dang)	{	hdg -= dang;		fly.rudder = -32767;	}
			else						{	hdg = HdgIntercept;	fly.rudder = 0;			}
			if((hdg == HdgIntercept) && (vel_ < 50000))
				AddAccel2Vel(2000);

			if(Range < 500)
			{
				vel_ = 100 * Range;
				if(Range < 50)
					ai.ManStep = 13;
			}

			CalcXYZVel();
			vel_y = 0;
			NewPosition (false);
			SetFlightParams ();
			break;
		}

		case 13:
		{
			COORDS3D point1, point2;
			GetTakeOffPoint(TP_SQUADRONSTART, point1);
			GetTakeOffPoint(TP_RUNWAYEND, point2);
			InterceptandRange(&point1, &point2);

			SWord deltahdg = HdgIntercept - hdg;
			if(deltahdg > dang)			{	hdg += dang;		fly.rudder =  32767;	}
			else if(-deltahdg > dang)	{	hdg -= dang;		fly.rudder = -32767;	}
			else						
			{
				hdg = HdgIntercept;
				fly.rudder = 0;
				ai.ManStep = 14;
				SetManoeuvreTime(255);
			}

			vel_  = 0;
			vel_x = 0;
			vel_y = 0;
			vel_z = 0;
			SetFlightParams ();
			break;
		}

		case 14:
		{
			if(!fly.numinsag)
			{
				AircraftAnimData* adptr = (AircraftAnimData*)Anim;
				adptr->acflaps = -manoeuvretime / 2;
				fly.thrustpercent = 0;
				fly.rpm  = (classtype->minrpm * manoeuvretime) / 255;
				fly.rpm1 = (classtype->minrpm * manoeuvretime) / 255;
				adptr->acrpm  = fly.rpm;
				adptr->acrpm1 = fly.rpm1;
			}
			if(!TimeLeft())
			{
				fly.rpm  = 0;
				fly.rpm1 = 0;

				if(!fly.numinsag)
				{
					AircraftAnimData* adptr = (AircraftAnimData*)Anim;
					adptr->acflaps = 0;
					adptr->acrpm  = 0;
					adptr->acrpm1 = 0;
				}

				if(nationality == NAT_RAF)
				{
					ai.ManStep = 15;
					SetManoeuvreTime(100);
				}
				else
					ai.ManStep = 18;
			}
			break;
		}

		case 15:
		{
			if(!TimeLeft())
			{
				if (formpos == 0)
					if (AssignFuelTruck())
					{
						ai.ManStep = 16;
						SetManoeuvreTime(6000);
					}
					else
						SetManoeuvreTime(1500);
				else
					if (fly.leadflight->movecode==movecode && fly.leadflight->ai.ManStep==16)
					{
						ai.ManStep = 16;
						SetManoeuvreTime(fly.leadflight->manoeuvretime+ +formpos);
					}
			}
			break;
		}

		case 16:
		{
			if(!TimeLeft())
			{
				if(fly.fuel_content[0] < 1000 * classtype->fueltankcap[0])
				{
					for(SWord i = 0; i < 4; i++)
						fly.fuel_content[i] = 1000 * classtype->fueltankcap[i];
					SetManoeuvreTime(60000);
				}
				else
				{
					Trans_Obj.ReloadWeapons(this);
					ai.ManStep = 16;
					SetManoeuvreTime(1000);
				}
			}
			break;
		}

		case 17:
		{
			if((formpos == 0) && (!TimeLeft()))
			{
				bool everyoneready = true;
				AirStrucPtr lead, ac;
				for(lead = this; lead; lead = lead->fly.nextflight)
					for(ac = lead; ac; ac = ac->Follower())
						if((ac->movecode != AUTO_LANDING) || (ac->ai.ManStep != 17))
							everyoneready = false;

				if(everyoneready)
					for(lead = this; lead; lead = lead->fly.nextflight)
						for(ac = lead; ac; ac = ac->Follower())
							if (!ac->AircraftDamaged())
							{
								ac->movecode = AUTO_TAKEOFF;
								ac->ai.ManStep = 0;
								ac->SetManoeuvreTime(0);
		
								const COORDS3D offsetE = { 1000000, 0, -1000000};
								const COORDS3D offsetW = {-1000000, 0, -1000000};
								ac->waypoint->target->World.X = ac->waypoint->World.X + offsetE.X;
								ac->waypoint->target->World.Y = ac->waypoint->World.Y + offsetE.Y;
								ac->waypoint->target->World.Z = ac->waypoint->World.Z + offsetE.Z;
							}
							else
							{}
				else
					SetManoeuvreTime(1000);
			}
			break;
		}

		case 18:
		{
			break;
		}
	}
}

void	MoveAirStruc::AutoStraffe()
{
}
void	MoveAirStruc::CheckBombingStatus()
{
	AirStrucPtr lead=this;
	if (lead->Leader())
		lead=lead->Leader();
	if (lead->formpos)
		lead=lead->fly.leadflight;
	else
	{
		for (;lead;lead=lead->fly.nextflight)
		{
			for (AirStrucPtr foll=lead;foll;foll=foll->Follower())
				if (foll->movecode==AUTO_BOMB)
					return;
		}
		if (EnoughDamage3D(ai.unfriendly))
			_Miles.SequenceAudible(FIL_MUSIC_OBJECTIVE_COMPLETED);
		else
			_Miles.SequenceAudible(FIL_MUSIC_OBJECTIVE_FAILED);
	}
}

void	MoveAirStruc::AutoBomb()
{
	if((waypoint) && (waypoint->wpname > 7))
		INT3;
	
	Bool IsLeader = TRUE;
	if((formpos != 0) || ((waypoint->World.Y > 200000) && (fly.leadflight)) )
		IsLeader = FALSE;

	if(ai.unfriendly == NULL)
	{
		if(IsLeader)
		{
			if((waypoint) && (waypoint->target))
				ai.unfriendly = *waypoint->target;
		}
		else
		{
			if((waypoint) && (waypoint->target))
				ai.unfriendly = *waypoint->target;

			if(ai.unfriendly == NULL)
				if((leader) && (Leader()->ai.unfriendly))
					ai.unfriendly = Leader()->ai.unfriendly;

			if(ai.unfriendly == NULL)
				if((fly.leadflight) && (fly.leadflight->ai.unfriendly))
					ai.unfriendly = fly.leadflight->ai.unfriendly;

			if(ai.unfriendly == NULL)
				INT3;
		}
	}

	if(classtype->aerobaticfactor == AEROBATIC_LOW)
		AutoBombHigh();
	else
		AutoBombDive();

}

void	MoveAirStruc::AutoBombHigh()
{
	if((formpos != 0) || ((waypoint->World.Y > 200000) && (fly.leadflight)) )
	{
		if(ai.ManStep == 0)
			ai.ManStep = 1;
		AutoBombFollow();
	}
	else
	{
		if(ai.ManStep == 0)
		{
			if((!CheckForWeapon(LT_BOMB)) && (!CheckForWeapon(LT_NAPALM)))
				ai.ManStep = 15;
			else
			{
				SHAPE.BombBayDoors(this,ANIM_BOMBDOORS_OPEN);
				ai.ManStep = 1;	

				AirStrucPtr callee = Follower();
				if(!callee)
					callee = fly.nextflight;
				if(callee)
					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_STARTINGTRGTRUN, MSG_SECONDRUN , *this, NULL, callee));
			}
		}

		if (!TimeLeft())
			if(ai.ManStep >= 13)
			{
				if(follower)
					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_CLEARINGAREA, MSG_CLEARINGAREA, *this, NULL, Follower()));
				waypoint = waypoint->NextWP(this);
				movecode = AUTO_FOLLOWWP;
				information = IF_OUT_POS;
				manoeuvretime = 0;
				ai.ManStep = 0;

				Trans_Obj.RaidEnd(ai.unfriendly);

				ai.unfriendly = NULL;
				SHAPE.BombBayDoors(this,ANIM_BOMBDOORS_CLOSE);
			}
			else
			{
				SLong dy = World.Y - ai.unfriendly->World.Y;
				FP falltime = 4.2 * FSqrt(dy) + 0.0015 * dy;
				SLong wx, wy, wz;
				MissManCampSky().GetWind(World.Y, wx, wy, wz);
				
				SelectedElement(ai.unfriendly, 1, &despos);
				despos.X = despos.X - falltime * wx * 0.0001;
				despos.Y = World.Y  - falltime * wy * 0.0001;
				despos.Z = despos.Z - falltime * wz * 0.0001;

				InterceptandRange (&despos);
				{
					FP f1 = -5.056e-9 * vel_;
					FP f2 =  9.421e-5 * vel_;

					FP ReqRange = f1 * falltime * falltime + f2 * falltime;
					
					if(Range < ReqRange - 1000)
					{
						HdgIntercept = hdg;
		 				CalcVelAlt (classtype->cruisevel);
						Bool level = CalcHdgRoll ();
						level&=AutoCalcPitch ();
						if(level)
							SetManoeuvreTime(falltime * 3);
					}
					else
					{
						AutoCalcPitch ();
						CalcVelAlt (classtype->cruisevel);
						CalcHdgRoll();
						UWord reqdeltahdg_pos;
						SWord reqdeltahdg_sign;
						SWord reqdeltahdg = SWord(HdgIntercept - hdg);
						Math_Lib.Pos(reqdeltahdg, reqdeltahdg_pos, reqdeltahdg_sign);
						if((reqdeltahdg_pos < ANGLES_1Deg) && (Range < ReqRange + 1000))
						{
							Trans_Obj.RaidAlert(ai.unfriendly);
							AirStrucPtr AFollower = FindABuddyWithPlayerGivenPriority();
							if((waypoint->World.Y > 200000) && (AFollower))
								_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_DROPBOMBS_L, MSG_STARTINGTRGTRUN, *this, NULL, AFollower));
							SetManoeuvreTime(falltime);
							
							{
								{
									Trans_Obj.DropOneBomb((mobileitem*)this, *currworld);
									ai.ManStep = 13;
								}
							}
						}
					}
				}
				CalcXYZVel();
			}

		if(ai.ManStep == 13) 
			if(Trans_Obj.DropOneBomb((mobileitem*)this, *currworld) == 0)
				ai.ManStep = 14;

		NewPosition ();
		SetFlightParams ();
	}
}

void	MoveAirStruc::AutoBombLow()
{
}

void	MoveAirStruc::AutoBombDive()
{
	if((!ai.unfriendly) && (waypoint) && (waypoint->target))
		ai.unfriendly = waypoint->target;
	
	ItemPtr thetarget = ai.unfriendly;
	
	if(World.Y > 250000)
		if(AirStrucPtr escortee = FindGroupLeader()->fly.leadflight)
			if(escortee->classtype->aerobaticfactor == AEROBATIC_LOW)
			{
				AutoBombFollow();
				return;
			}
	
	const int flightpos = position();

	switch(ai.ManStep)
	{
		case 0:
		{
			if((formpos) || ((fly.leadflight) && (fly.leadflight->classtype->aerobaticfactor == AEROBATIC_LOW)))
				AutoBombFollow();
			else
			{
				int MaxOrbitAlt = ai.unfriendly->World.Y + 150000;
				if((waypoint) && (waypoint->World.Y > MaxOrbitAlt)) MaxOrbitAlt = waypoint->World.Y;
				MaxOrbitAlt += 10000;
				int MinOrbitAlt = MaxOrbitAlt - 20000;
				AutoOrbit(ai.unfriendly->World, 550000);
				if(World.Y > MaxOrbitAlt)	PitchIntercept = ANGLES_320Deg;
				else 
				if(World.Y < MinOrbitAlt)	PitchIntercept = ANGLES_10Deg;
				else						PitchIntercept = ANGLES_0Deg;
				AutoCalcPitch();
				CalcXYZVel();
				NewPosition ();
				SetFlightParams ();
			}
			if((!formpos) && (ai.unfriendly) && (!TimeLeft()))
			{
				bool targfree = true;
				for(int i = 0; (targfree) && (i < ArtInt::ACARRAYSIZE); i++)
					if(ArtInt::ACArray[i])
					{
						AirStrucPtr as = ArtInt::ACArray[i]->GetLeadAc();
						if(		(as->nationality == nationality)
							&&	(as->movecode == AUTO_BOMB)
							&&	(as->ai.unfriendly == ai.unfriendly)
							&&	((as->AnyoneInPhaseN(1)) || (as->AnyoneInPhaseN(2)))		)
							targfree = false;
					}

				if(targfree)
				{
					for(AirStrucPtr ld = this; ld; ld = ld->fly.nextflight)
						for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
							ac->ai.ManStep = 1;
				}
				else
					SetManoeuvreTime(500);
			}
			break;
		}
		case 1:
		case 2:
		{
			int MaxOrbitAlt = ai.unfriendly->World.Y + 150000;
			if((waypoint) && (waypoint->World.Y > MaxOrbitAlt)) MaxOrbitAlt = waypoint->World.Y;

			MaxOrbitAlt += 10000;
			int MinOrbitAlt = MaxOrbitAlt - 20000;

			AirStrucPtr MyLeader = NULL;
			Bool CanFollow = FALSE;
			if(ai.ManStep == 1)
			{
				if(fly.leadflight)	MyLeader = fly.leadflight;
				if(leader)			MyLeader = (AirStruc*)leader;
				if((MyLeader) && (MyLeader->movecode == AUTO_BOMB) && (MyLeader->ai.ManStep == 1))
					CanFollow = TRUE;
			}
			if(CanFollow)
				AutoFollowWpWing(MyLeader);
			else
			{
				AutoOrbit(ai.unfriendly->World, 500000);
				if(World.Y > MaxOrbitAlt)	PitchIntercept = ANGLES_320Deg;
				else 
				if(World.Y < MinOrbitAlt)	PitchIntercept = ANGLES_10Deg;
				else						PitchIntercept = ANGLES_0Deg;
				AutoCalcPitch();
				CalcXYZVel();
				NewPosition ();
				SetFlightParams ();
			}

			if(ai.ManStep == 1)
			{
				bool canstartattack = false;
				if(formpos == 0)
				{
					canstartattack = true;
					if(!TimeLeft())
					{
						if(EnoughDamage3D(ai.unfriendly))
							for (AirStrucPtr lead = *this;lead;lead=lead->fly.nextflight)
		 						for (AirStrucPtr foll=lead;foll;foll=foll->Follower())
									foll->ai.ManStep = 15;
						else
							SetManoeuvreTime(1000);
					}

				}
				else
					if((AnyoneInPhaseN(3)) && (!AnyoneInPhaseN(2)))
						canstartattack = true;

				if(canstartattack)
				{
					int ElementNumber = 0;
					int ACNumber = (int)uniqueID.count - (int)FindLeadUID();
					ACNumber &= 0x3f;
					ai.unfriendly = SelectTarget(thetarget, &ElementNumber, ACNumber);
					ai.manoeuvre = (MANOEUVRE)ElementNumber;
					ai.ManStep = 2;
					SetManoeuvreTime(256);
					if(!SelectedElement(ai.unfriendly, ElementNumber))
					{
						AirStrucPtr buddy = FindBuddy();
						if(buddy)
							_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_TARGETNOTIDENTIFIED, MSG_CLEAR_RPT , *this, NULL, buddy));
						ai.ManStep = 15;
					}
				}
			}

			if(ai.ManStep == 2)
				if(!TimeLeft())
					if(CheckForAnyWeapon())
					{
						ChooseAWeapon();
						ai.ManStep = 3;
						if((!formpos) && (follower))
							if(weap.weapontype == LT_BOMB)
								_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_STARTINGTRGTRUN, MSG_SECONDRUN , *this, NULL, Follower()));
							else
								_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_STRAFTARGET, MSG_SECONDRUN , *this, NULL, Follower()));
					}
					else
						ai.ManStep = 15;
			break;
		}
		
		case 3:
		{
			if((fly.pModel->Type != AT_JU87B) || (weap.weapontype != LT_BOMB))
			{
				Trans_Obj.RaidAlert(ai.unfriendly);
				ai.ManStep = 4;
			}

			{
				information = IF_OUT_POS;
				int ElementNumber = (int)ai.manoeuvre;
				bool targetlive = SelectedElement(ai.unfriendly, ElementNumber, &despos);
				if(!targetlive)
				{
					int ElementNumber = 0;
					int ACNumber = (int)uniqueID.count - (int)FindLeadUID();
					ACNumber &= 0x3f;
					ai.unfriendly = SelectTarget(thetarget, &ElementNumber, ACNumber);
					ai.manoeuvre = (MANOEUVRE)ElementNumber;
					targetlive = SelectedElement(ai.unfriendly, ElementNumber, &despos);
					ai.manoeuvre = (MANOEUVRE)ElementNumber;
				}

				if(weap.weapontype == LT_BOMB)
				{
					SLong error = 3840 - 10 * ai.combatskill;
					if(formpos & 0x01)	despos.X += error;
					else				despos.X -= error;
					if(formpos & 0x01)	despos.Z += error;
					else				despos.Z -= error;
				}

				InterceptandRange (&despos);
				if(-SWord(PitchIntercept) > ANGLES_75_5Deg)
				{
					Trans_Obj.RaidAlert(ai.unfriendly);

					ai.ManStep = 4;
					if((!formpos) && (follower))
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_STARTINGTRGTRUN, MSG_SECONDRUN , *this, NULL, Follower()));
				}

				PitchIntercept = ANGLES_0Deg;
				AutoCalcPitch ();

				UWord reqdeltahdg_pos;
				SWord reqdeltahdg_sign;
				SWord reqdeltahdg = SWord(HdgIntercept - hdg);
				Math_Lib.Pos(reqdeltahdg, reqdeltahdg_pos, reqdeltahdg_sign);
				if(reqdeltahdg_pos > ANGLES_5Deg)
				{
					SWord DesRoll = MAXCOMBATROLL;
					if(reqdeltahdg_sign == -1)
						DesRoll = -DesRoll;
					roll += RequiredDRollSub(DesRoll);
					hdg  += (Angles)(CalcHdg());
				}
				else
					CalcHdgRoll ();

				CalcVelAlt(classtype->cruisevel);
				CalcXYZVel();
				NewPosition ();
				SetFlightParams ();
			}
			break;
		}

		case 4:
		{	
			if(!fly.numinsag)
			{
				AircraftAnimData* adptr = (AircraftAnimData*)Anim;
				SWord brakes = adptr->acbreak;
				if(brakes < 255)
				{
					brakes += 2.5 * Timer_Code.FRAMETIME;
					if(brakes > 255)
						brakes = 255;
					adptr->acbreak = brakes;
				}
			}

			information = IF_OUT_POS;
			int ElementNumber = (int)ai.manoeuvre;
			bool targetlive = SelectedElement(ai.unfriendly, ElementNumber, &despos);
			if(!targetlive)
			{
				int ElementNumber = 0;
				int ACNumber = (int)uniqueID.count - (int)FindLeadUID();
				ACNumber &= 0x3f;
				ai.unfriendly = SelectTarget(thetarget, &ElementNumber, ACNumber);
				ai.manoeuvre = (MANOEUVRE)ElementNumber;
				targetlive = SelectedElement(ai.unfriendly, ElementNumber, &despos);
				ai.manoeuvre = (MANOEUVRE)ElementNumber;
			}

			if(weap.weapontype == LT_BOMB)
			{
				SLong error = 20000 - 50 * ai.combatskill;
				if(formpos & 0x01)	despos.X += error;
				else				despos.X -= error;
				if(formpos & 0x01)	despos.Z += error;
				else				despos.Z -= error;
			}

			InterceptandRange (&despos);
			CalcVelAlt(1750000);

			AutoCalcPitch ();

			UWord reqdeltahdg_pos;
			SWord reqdeltahdg_sign;
			SWord reqdeltahdg = SWord(HdgIntercept - hdg);
			Math_Lib.Pos(reqdeltahdg, reqdeltahdg_pos, reqdeltahdg_sign);
			if(reqdeltahdg_pos > ANGLES_5Deg)
			{
				SWord DesRoll = MAXCOMBATROLL;
				if(reqdeltahdg_sign == -1)
					DesRoll = -DesRoll;
				roll += RequiredDRollSub(DesRoll);
				hdg  += (Angles)(CalcHdg());
			}
			else
				CalcHdgRoll ();

			CalcXYZVel();
			NewPosition ();
			SetFlightParams ();

			int TimeToLevelOut = -(SWord)pitch * 100 / classtype->maxpitchrate;
			int HeightLoss = -TimeToLevelOut * vel_y / 20000;
			HeightLoss = HeightLoss * 11 / 10;
			SWord DiveTimeLeft = 1;
			if(vel_y < 0) 
			{
				FP fDiveTimeLeft = -((FP)World.Y - (FP)despos.Y - (FP)HeightLoss - 10000.0) * 10000.0 / (FP)vel_y;
				if(fDiveTimeLeft < 32767)
					DiveTimeLeft = fDiveTimeLeft;
			}

			UWord deltahdg_pos	,deltapitch_pos;
			SWord deltahdg_sign	,deltapitch_sign;

			Math_Lib.Pos((SWord)(PitchIntercept - pitch), deltapitch_pos, deltapitch_sign);
			Math_Lib.Pos((SWord)(HdgIntercept   - hdg  ), deltahdg_pos  , deltahdg_sign  );
				
			if(classtype->visible != JU87)
				if((deltapitch_pos < ANGLES_2_5Deg) && (deltahdg_pos < ANGLES_2_5Deg) && (targetlive))
					if((Range < (vel_ + classtype->muzzlevel) / 100) && (DiveTimeLeft > 150))					
					{
						if(fly.numinsag)
							Fake_Damage.HitGroup(ai.unfriendly, ItemPtr(this), Art_Int.CountSquadronSize(this) * 2);
						else
							FireABullet(100);
					}

			if(DiveTimeLeft < 0)
				ai.ManStep = 5;

			if((classtype->visible == JU87) && (World.Y - ai.unfriendly->World.Y < 70000))
				ai.ManStep = 5;

			break;
		}

		case 5:
		{
			if(SWord(pitch) > ANGLES_10Deg)
			{
				if(!fly.numinsag)
				{
					AircraftAnimData* adptr = (AircraftAnimData*)Anim;
					SWord brakes = adptr->acbreak;
					if(brakes > 0)
					{
						brakes -= 2.5 * Timer_Code.FRAMETIME;
						if(brakes < 0)
							brakes = 0;
						adptr->acbreak = brakes;
					}
				}
			}

			int ElementNumber = (int)ai.manoeuvre;
			bool targetlive = SelectedElement(ai.unfriendly, ElementNumber, &despos);
			HdgIntercept = hdg;
			PitchIntercept = ANGLES_20Deg;
			AutoCalcPitch();
			CalcHdgRoll();
			AddAccel2Vel(CalcAccel(classtype->maxvel));

			CalcXYZVel();
			NewPosition ();
			SetFlightParams ();

			if(weap.weapontype == LT_BOMB)
			{
				if(targetlive)
				{
					FP timetotarget;
					if(FP(vel_x) * FP(vel_x) > FP(vel_z) * FP(vel_z))
						timetotarget = (despos.X - World.X) * 10000.0 / vel_x;
					else
						timetotarget = (despos.Z - World.Z) * 10000.0 / vel_z;

					FP vertpos = World.Y + vel_y * timetotarget * 0.0001 - 0.5 * 0.098065 * timetotarget * timetotarget;
					if(vertpos > despos.Y)
					{
						Trans_Obj.DropOneBomb((mobileitem* )this,*currworld);
						Trans_Obj.DropOneBomb((mobileitem* )this,*currworld);

						if((!formpos) && (follower))
							_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_DROPBOMBS_L, MSG_STARTINGTRGTRUN, *this, NULL, Follower()));

					}
				}
			}
	
			if((SWord(pitch) > 0) && (World.Y > despos.Y + 75000))
				ai.ManStep = 15;

			break;
		}

		case 15:
		{
			AirStrucPtr MyLeader = NULL;
			if(fly.leadflight) MyLeader = fly.leadflight;
			if(leader) MyLeader = (AirStruc*)leader;
			if((MyLeader) && (MyLeader->ai.ManStep == 15))
				AutoFollowWpWing();
			else
			{
				AutoOrbit(ai.unfriendly->World, 600000);
				if(World.Y - ai.unfriendly->World.Y < 300000)	PitchIntercept = ANGLES_5Deg;
				else											PitchIntercept = ANGLES_0Deg;
				AutoCalcPitch();
				CalcXYZVel();
				NewPosition ();
				SetFlightParams ();
			}

			if(formpos == 0)
			{
				bool finished = true;
				for(AirStrucPtr lead = this; (lead) && (finished); lead = lead->fly.nextflight)
					for (AirStrucPtr foll = lead; (foll) && (finished); foll = foll->Follower())
						if(foll->ai.ManStep != 15)
							finished = false;

				if(finished)
				{
					Trans_Obj.RaidEnd(thetarget);

					WayPointPtr oldwaypoint = waypoint;
					for (AirStrucPtr lead = *this;lead;lead=lead->fly.nextflight)
						for (AirStrucPtr foll=lead;foll;foll=foll->Follower())
							if(		((foll->movecode == AUTO_BOMB) || (foll->movecode == AUTOSAG_BOMBAPPROACH))
								&&	(foll->waypoint == oldwaypoint)	)
							{
								foll->movecode = AUTO_FOLLOWWP;
								foll->information = IF_OUT_POS;
								foll->manoeuvretime = 0;
								foll->waypoint = foll->waypoint->NextWP(foll);
								foll->ai.unfriendly = NULL;
							}
				}
			}

			break;
		}
 
		break;
	}
}

void MoveAirStruc::AutoBombFollow()
{
	AirStrucPtr lf = NULL;
	Bool GoToAutoFollowWp = FALSE;

	if(leader)
		lf = Leader();
	else
		lf = fly.leadflight;

	if(lf == NULL) 
		INT3;

	if((lf->fly.numinsag) && (lf->fly.expandedsag))
		lf = lf->fly.expandedsag;

	AutoFollowWpWing(lf);

	switch(ai.ManStep)
	{
		case 0:
		{
			if(lf->movecode == AUTO_FOLLOWWP)
				GoToAutoFollowWp = TRUE;
			break;
		}

		case 1:
		{
			SHAPE.BombBayDoors(this,ANIM_BOMBDOORS_OPEN);
			if(lf->ai.ManStep == 13)	
			{
				SetManoeuvreTime(Math_Lib.rnd(512));
				ai.ManStep = 12;
				if(!formpos)
					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_DROPBOMBS_F, MSG_STARTINGTRGTRUN, lf, NULL, this));
			}
			if(lf->movecode == AUTO_FOLLOWWP)
				GoToAutoFollowWp = TRUE;
			break;
		}

		case 12:
		{
			if(!TimeLeft())
				ai.ManStep = 13;
			break;
		}

		case 13:
		{
			if(Trans_Obj.DropOneBomb((mobileitem* )this,*currworld) == 0)
			{
				SHAPE.BombBayDoors(this,ANIM_BOMBDOORS_CLOSE);
				ai.ManStep = 5;
			}
			break;
		}

		case 5:
		{
			if(lf->movecode == AUTO_FOLLOWWP)
				GoToAutoFollowWp = TRUE;
			break;
		}
		break;
	}

	if(GoToAutoFollowWp)
	{
		movecode = AUTO_FOLLOWWP;
		information = IF_OUT_POS;
		if(classtype->aerobaticfactor == lf->classtype->aerobaticfactor)
			waypoint = lf->waypoint;
		else
			waypoint = waypoint->NextWP(this);
		SetManoeuvreTime(0);
		ai.unfriendly = NULL;
	}
}

void MoveAirStruc::AutoOrbit(COORDS3D centre, int radius)
{
	centre.Y = World.Y;
	InterceptandRange(&centre);
	
	ANGLESInst oldhdgint = HdgIntercept;

	FP HdgOffset = ANGLES_90Deg;

	FP RadiusCorrector = (FP)Range / (FP)radius - 1.0;
	MODLIMIT(RadiusCorrector, 1);
	HdgOffset -= RadiusCorrector * HdgOffset;
	HdgIntercept += (Angles)((SWord)HdgOffset);
	
	SWord reqdeltahdg = SWord(HdgIntercept - hdg);
	SWord reqdeltahdg_pos;
	if(reqdeltahdg >= 0) reqdeltahdg_pos =  reqdeltahdg;
	else				 reqdeltahdg_pos = -reqdeltahdg;
	if((reqdeltahdg_pos < ANGLES_ThirdDeg) && (RadiusCorrector > -1) && (RadiusCorrector < 1))
	{
		if(reqdeltahdg > 0) HdgIntercept = hdg + ANGLES_ThirdDeg;
		else				HdgIntercept = hdg - ANGLES_ThirdDeg;
	}
	CalcHdgRoll();

	HdgIntercept = oldhdgint;

}

int	AirStruc::ModifyHdgRangeForFormation(int dhori)
{

	if((dhori != 0) && (Range != 0))
	{
		FP fract = FP(dhori) / FP(Range);
		MODLIMIT(fract, 1.0);
		HdgIntercept += 10172.9 * fract + 2997.1 * fract * fract * fract;
	}
	
	return Range;
}

COORDS3D* AirStruc::InterceptandRangeFindDesPosAndVel ()
{
	WaypointOffsetSub wos;
	GenWaypointOffsetSub(formation,wos,(duty&PACK_AM_MASK)==PACK_AM_ATTACHED);
	despos=*FindDesPos ();
	despos.Y+=wos.deltavert;
	int	dtime=wos.deltatime;
	InterceptandRange(&despos);
	ModifyHdgRangeForFormation(wos.deltahori);
	SWord dHdg, dPitch;
	SLong dVel;
	WindTrackCorrection(vel_, HdgIntercept, PitchIntercept, dVel, dHdg, dPitch);
	HdgIntercept   += dHdg;
	PitchIntercept += dPitch;

	if (waypoint)
	{
		if (!waypoint->ETA)
		{
			int	reqvel=waypoint->_vel;
			if (reqvel==0)
				reqvel = 0.85 * CalcMaxVelSL();
			int reqtime=(Range*10000.0/reqvel);
			ai.DesEta()=
				waypoint->ETA=
					reqtime+(timeofday+dtime);

			reqvel=(Range*10000.0/reqtime);

			ai.DesVel()=
				reqvel;
			ai.LastClipped()=NULL;
		}
		else if (waypoint->ETA!=ai.DesEta())
		{
			int dt=waypoint->ETA-(timeofday+dtime);
			if (dt)
			{
				int	reqvel=(Range*10000.0/dt);
				reqvel += dVel;

				if(!((classtype->visible == ME109) && (reqvel < classtype->minvel)))
				{
					int minvel = classtype->bestclimbvel;
					if (reqvel < minvel || reqvel > classtype->maxvel)
					{
						if (reqvel < minvel)
							reqvel = minvel;
						else
							reqvel=classtype->maxvel;
						int reqtime=(Range*10000.0/reqvel);
						if (ai.LastClipped()!=waypoint)
						{
							waypoint->ETA=reqtime+(timeofday+dtime);
							ai.LastClipped()=waypoint;
						}
					}
				}
				else
					reqvel = classtype->cruisevel;

				ai.DesEta()=waypoint->ETA;
				ai.DesVel()=reqvel;


			}
			else
				ai.DesVel()=0;
		}
		else
			ai.LastClipped()=NULL;

	}
	else
		ai.DesVel()=0;
	if(wos.deltahori > 0)
		desposrange += wos.deltahori;
	else
		desposrange -= wos.deltahori;

	return	&despos;
}

COORDS3D* AirStruc::FindDesPos ()
{
	COORDS3D	*base=NULL;
	if (waypoint)
	{
		despos=waypoint->World;
		desposrange= waypoint->range;

		if (waypoint->target != NULL)
		{
			base = &waypoint->target->World;
		}else
		{
			if (fly.backupWP == NULL)
			{
				despos=waypoint->World;
			return (&despos);
			}else
			{
				if (fly.backupWP->target != NULL)
				{
					base = &fly.backupWP->target->World;
				}else
				{
					base = &fly.backupWP->World;
				}
			}

		}

		if (base)
		{
			despos.X += base->X;
				despos.Y += base->Y;

			despos.Z += base->Z;
		}
	}
	else
	{
		INT3;
		assert(ai.homebase && "Null waypoint pointer and no home to go to!");
		despos=ai.homebase->World;
		despos.Y+=METRES800;
		desposrange= METRES1600;
	}
	if (despos.Y<=0)
	{																																	 		despos.Y=Land_Scape.GetGroundLevel(despos)-despos.Y;
	}
	return(&despos);

}

COORDS3D* mobileitem::FindDesPos ()
{
 	return	waypoint->FindDesPos();
}

COORDS3D* FindDesPos(WayPointPtr w)	{return (w->FindDesPos());}

COORDS3D* WayPoint::FindDesPos ()
{
	COORDS3D	*base,*offset;

	if (this==NULL)
		_Error.EmitSysErr("still moving off end of list");

	desposrange= range;
	if (target != NULL)
	{
		if (target->uniqueID.count<WayPointBAND || target->uniqueID.count>=WayPointBANDEND)
			base = &target->World;
		else
			base=::FindDesPos(*target);
		offset = &World;
		if (base->Y==0 && offset->Y<0)
		{
			base->Y=Land_Scape.GetGroundLevel(*base);
			offset->Y=-offset->Y;
		}

		despos.X = base->X + offset->X;

			despos.Y = base->Y + offset->Y;

		despos.Z = base->Z + offset->Z;
	}
	else
	{
		if (World.Y<=0)
		{	
			int	gl=Land_Scape.GetGroundLevel(this);
			if (gl!=0)
			World.Y=gl-World.Y;
		}
		despos=World;
	}

	return (&despos);

}
	
int item::Distance3D (COORDS3D* target)
{
	SLong deltax = target->X - World.X;
	SLong deltay = target->Y - World.Y;
	SLong deltaz = target->Z - World.Z;
	return Math_Lib.distance3d (deltax,deltay,deltaz);
}

int item::Distance3D (COORDS3D* subject, COORDS3D* target)
{
	SLong deltax = target->X - subject->X;
	SLong deltay = target->Y - subject->Y;
	SLong deltaz = target->Z - subject->Z;
	return Math_Lib.distance3d (deltax,deltay,deltaz);
}

FP item::Distance3DSquared (COORDS3D* target)
{
	FP deltax = FP(target->X) - World.X;
	deltax*=deltax;
	FP deltay = FP(target->Y) - World.Y;
	deltay*=deltay;
	FP deltaz = FP(target->Z) - World.Z;
	deltaz*=deltaz;
	return	deltax+deltay+deltaz;
}


FP item::DistanceApprox(COORDS3D* coords1, COORDS3D* coords2)
{
	FP d1 = FP(coords1->X) - coords2->X;	if(d1 < 0)	d1 *= -1;
	FP d2 = FP(coords1->Y) - coords2->Y;	if(d2 < 0)	d2 *= -1;
	FP d3 = FP(coords1->Z) - coords2->Z;	if(d3 < 0)	d3 *= -1;

	if(d2 > d1)	{FP temp = d1;	d1 = d2;	d2 = temp;	}
	if(d3 > d1)	{FP temp = d1;	d1 = d3;	d3 = temp;	}

	return(d1 + 0.385 * (d2 * d2 + d3 * d3) / d1);
}


void item::InterceptandRange (COORDS3D* target)
{
	SLong deltax = target->X - World.X;
	SLong deltay = target->Y - World.Y;
	SLong deltaz = target->Z - World.Z;
	Math_Lib.HighIntercept (deltax,deltay,deltaz,Range,HdgIntercept,PitchIntercept);
}
void item::InterceptandRange (COORDS3D* subject, COORDS3D* target)

{


	SLong deltax = target->X - subject->X;
	SLong deltay = target->Y - subject->Y;
	SLong deltaz = target->Z - subject->Z;
	Math_Lib.Intercept (deltax,deltay,deltaz,Range,HdgIntercept,PitchIntercept);
	
}

Bool formationitem::CalcVelSub (SLong reqvel)

{
	SLong	accel, deltavel;
	SWord	deltavel_sign;	
	ULong	deltavel_pos;
	SLong	climb_vel;

	UWord	roll_pos;
	SWord	roll_sign;

	WheeledType* classtype=formationitem::classtype;
	if (((SWord)pitch) > ANGLES_0Deg)
	{
		climb_vel = (classtype->maxvel - classtype->bestclimbvel) *
									(SWord) (classtype->bestclimbpitch - pitch)/(ANGLES)classtype->bestclimbpitch;
	}else
	{
		climb_vel = (classtype->maxdivevel - 20000 - classtype->maxvel) *
									((SWord) pitch)/ANGLES_90Deg;

		climb_vel = classtype->maxvel - climb_vel;
		
	}

	if (((SWord)pitch) > ANGLES_0Deg)
	{
		Math_Lib.Pos ((SWord)roll,roll_pos,roll_sign);
		climb_vel =   climb_vel * (SWord) (MAXCOMBATROLL - roll_pos)/MAXCOMBATROLL;

		climb_vel = classtype->bestclimbvel + climb_vel;
	}

	if (climb_vel > (classtype->maxdivevel-20000))
		climb_vel = classtype->maxdivevel-20000;
	if (climb_vel < MPH40)
		climb_vel = MPH40;
	if (slowdownleader)
		if (formpos&InWingMAX)
			climb_vel-=50000;
		else
			climb_vel-=80000;
	slowdownleader=FALSE;
	if (reqvel > climb_vel)
	 	reqvel = climb_vel;



	deltavel = (SLong) (reqvel - vel_);
	accel	=  classtype->maxaccel * Timer_Code.FRAMETIME / 10;

	if(deltavel >= 0)
	{	deltavel_pos = deltavel;
		deltavel_sign = MathLib::POSITIVE;	}
	else
	{	deltavel_pos = -deltavel;
		deltavel_sign = MathLib::NEGATIVE;	}
	
	if (accel>deltavel_pos)
	{
		if (deltavel_sign == MathLib::NEGATIVE)
		 vel_ -= deltavel_pos;
		else
		 vel_ += deltavel_pos;
		return(TRUE);
	}
	else
	{
		if (deltavel_sign == MathLib::NEGATIVE)
		 vel_ -= accel;
		else
		 vel_ += accel;
		return(FALSE);
	}
}

Bool AirStruc::CalcVelWing (AirStrucPtr lf, SLong Dist)
{
	Bool RetVal;
	if(Dist >= METRES1000)
		RetVal = CalcVelAlt(1e9);
	else
	{
		SLong ReqVel = 0;
		if(Dist > 0)
		{
			SLong MaxAcc = -CalcAccel(0);
			FP ThingToSqrt = FP(MaxAcc) * 2000.0 * Dist;
			if(ThingToSqrt > 0)
				ReqVel = lf->vel_ + FSqrt(ThingToSqrt);
			else
				ReqVel = lf->vel_;
		}
		else
		{
			SLong MaxAcc = CalcAccel(1000000000);
			FP ThingToSqrt = FP(MaxAcc) * 2000.0 * -Dist;
			if(ThingToSqrt > 0)
				ReqVel = lf->vel_ - FSqrt(ThingToSqrt);
			else
				ReqVel = lf->vel_;
		}

		if(ReqVel < classtype->minvel)
			ReqVel = classtype->minvel;

		RetVal = CalcVelAlt(ReqVel);
		if((Dist > 0) && (vel_ > ReqVel))
		{
			vel_ = ReqVel;
			RetVal = FALSE;
		}
		if((Dist < 0) && (vel_ < ReqVel))
		{
			vel_ = ReqVel;
			RetVal = FALSE;
		}

	}
	return(RetVal);
}

Bool AirStruc::SideSlip (AirStrucPtr lf)
{

		SLong	dvel;

		PitchIntercept = lf->pitch;
		AutoCalcPitch();

		hdg 	= lf->hdg;

		SimpleMoveToRoll(lf->roll);

		dvel = vel_ - lf->vel_;
		if(dvel < 0) 
			dvel *= -1;
		
		if (dvel < 5000)
			dvel = 5000;
		vel_ = lf->vel_ + dvel;

		if(Range)
		{
			vel_x = lf->vel_x + SLong(dvel * (despos.X - World.X) / Range);
			vel_y = lf->vel_y + SLong(dvel * (despos.Y - World.Y) / Range);
			vel_z = lf->vel_z + SLong(dvel * (despos.Z - World.Z) / Range);
		}
		else
		{
			vel_x = lf->vel_x;
			vel_y = lf->vel_y;
			vel_z = lf->vel_z;
		}

		SWord DeltaX = (SWord)(despos.X - World.X);
		SWord DeltaY = (SWord)(despos.Y - World.Y);
		SWord DeltaZ = (SWord)(despos.Z - World.Z);
		if(DeltaX < 0) DeltaX *= -1;
		if(DeltaY < 0) DeltaY *= -1;
		if(DeltaZ < 0) DeltaZ *= -1;

		if((DeltaX < 50) && (DeltaY < 50) && (DeltaZ < 50))
			return TRUE;
		else
			return FALSE;
}

Bool AirStruc::SideSlide (AirStrucPtr lf)
{
	hdg = lf->hdg;

	COORDS3D GlobDelta, LocDelta;
	GlobDelta.X = despos.X - World.X;
	GlobDelta.Y = despos.Y - World.Y;
	GlobDelta.Z = despos.Z - World.Z;

	RotateToHdg(GlobDelta, LocDelta, hdg);

	SLong desroll = 2 * LocDelta.X;
	MODLIMIT(desroll, ANGLES_45Deg);
	SimpleMoveToRoll((SWord)desroll);

	SLong despitch = (LocDelta.Y * ANGLES_FRACT) / Range;
	MODLIMIT(despitch, ANGLES_15Deg);
	PitchIntercept = (Angles)despitch;
	SLong AbsDx = LocDelta.X;
	if(AbsDx < 0) AbsDx *= -1;
	AbsDx /= 2;
	if(AbsDx > ANGLES_20Deg) AbsDx = ANGLES_20Deg;
	PitchIntercept += AbsDx;
	AutoCalcPitch();

	SWord VelHdg = (SWord)hdg + (2 * (SWord)roll) / 10;

	Float SinHdg, CosHdg, SinPitch, CosPitch;
	Math_Lib.high_sin_cos (pitch,  SinPitch, CosPitch);
	Math_Lib.high_sin_cos ((Angles)VelHdg, SinHdg,   CosHdg);

	if(LocDelta.Z > 100000)
		CalcVelAlt();
	else
	{
		SLong ReqVel = 0;
		SWord MaxAcc = 0;
		if(LocDelta.Z > 0)
			MaxAcc = CalcAccel(0);
		else
			MaxAcc = CalcAccel(2000000000);

		FP ThingToSqrt = (-MaxAcc * LocDelta.Z) * 2000.0;
		if(ThingToSqrt <= 0)
			ReqVel = fly.leadflight->vel_;
		else
			if(LocDelta.Z > 0)
				ReqVel = fly.leadflight->vel_ + FSqrt(ThingToSqrt);
			else
				ReqVel = fly.leadflight->vel_ - FSqrt(ThingToSqrt);
		
		CalcVelAlt(ReqVel);
	}

	vel_y			= vel_ * SinPitch;
	SLong velhori	= vel_ * CosPitch;
	vel_x			= velhori * SinHdg;
	vel_z			= velhori * CosHdg;

	NewPosition ();
	SetFlightParams ();


	if(GlobDelta.X < 0) GlobDelta.X *= -1;
	if(GlobDelta.Y < 0) GlobDelta.Y *= -1;
	if(GlobDelta.Z < 0) GlobDelta.Z *= -1;

	if((GlobDelta.X < 5000) && (GlobDelta.Y < 5000) && (GlobDelta.Z < 5000))
		return TRUE;
	else
		return FALSE;
}

Bool formationitem::CalcHdgRollFlat ()

{
	SWord	reqdeltahdg,deltaroll;
	SLong	allowedturn;
	UWord	reqdeltahdg_pos;
	SWord	reqdeltahdg_sign;

	reqdeltahdg = 	(SWord) (hdg - HdgIntercept);
	if (Status.size==AirStrucSize)
		MoveRollToZero(reqdeltahdg);
	else
		roll = ANGLES_0Deg;

	Math_Lib.Pos ((SWord) reqdeltahdg, reqdeltahdg_pos,reqdeltahdg_sign);
	allowedturn = ANGLES_30Deg * Timer_Code.FRAMETIME/ 100;
	if (reqdeltahdg_pos < allowedturn)
	{
		hdg = HdgIntercept;
		return(TRUE);

	}else
	{
		if (reqdeltahdg_sign==Math_Lib.POSITIVE)
		{
			hdg =  hdg - (Angles) allowedturn; 
		}else
		{
			hdg =  hdg + (Angles) allowedturn;
		}
	}
	return(FALSE);

}

void	formationitem::MoveRollToZero(SWord	reqdeltahdg)
{
	AirStrucPtr	This=*this;
	roll+=(Angles)This->RequiredDRoll(0);
	if((This != Persons2::PlayerSeenAC) && (This != Persons2::PlayerGhostAC))
	{
		This->fly.rudder = -MAXRUDDER * reqdeltahdg/ANGLES_20Deg;
		This->fly.aileron = 0;
	}
}

Bool AirStruc::CalcHdgRoll ()
{
	return AirStruc::CalcHdgRoll ((SWord) (hdg - HdgIntercept));
}
Bool AirStruc::CalcHdgRoll (SWord reqdeltahdg)

{
	SWord	deltaroll,currroll,tanroll;
	UWord	reqdeltahdg_pos;
	SWord	reqdeltahdg_sign;
	SLong	deltahdg;
	UWord	deltahdg_pos;
	SWord	deltahdg_sign;
	Bool	retval=FALSE;

	if (Save_Data.flightdifficulty [FD_WINDEFFECTS])
				WindCorrection();
	Math_Lib.Pos ((SWord) reqdeltahdg, reqdeltahdg_pos,reqdeltahdg_sign);
	if((reqdeltahdg_pos < ANGLES_ThirdDeg) && (roll != ANGLES_0Deg))
		retval=RollLevel (reqdeltahdg);
	else
	{
		deltaroll = RequiredDRoll (reqdeltahdg);
		roll	 += (Angles) deltaroll;
		deltahdg = CalcHdg();
		Math_Lib.Pos ((SWord) deltahdg, deltahdg_pos,deltahdg_sign);
		if (deltahdg_pos <reqdeltahdg_pos)
		{
			hdg =  hdg + (Angles) deltahdg; 
		}else
		{
			retval=RollLevel (reqdeltahdg);
		}
	}
	return(retval);
}

SLong AirStruc::CalcHdg ()
{

	SWord	currroll,tanroll;
	SLong	deltahdg;
	UWord	deltahdg_pos;
	SWord	deltahdg_sign;
	Bool	retval=FALSE;
	UWord	reqdeltahdg_pos;
	SWord	reqdeltahdg_sign;
	MODEL& MOD = *fly.pModel;

		FP froll = FP(SWord(roll)) / FP(ANGLES_90Deg);
		if(froll >  1.0)	froll =  2.0 - froll;
		if(froll < -1.0)	froll = -2.0 - froll;
		FP froll5  = froll * froll * froll * froll * froll;
		FP froll15 = froll5 * froll5 * froll5;
		tanroll = 400.0 * froll + 1250.0 * froll5 + 2500.0 * froll15;

		MODLIMIT(tanroll, 256 * 9);
		if (vel_==0)
			vel_=1;
		FP fdeltahdg = (38000.0 * tanroll * Timer_Code.FRAMETIME) / vel_;
		if(fdeltahdg >  32767) fdeltahdg =  32767;
		if(fdeltahdg < -32767) fdeltahdg = -32767;
		deltahdg = fdeltahdg;

		int maxdelta = (CalcMaxPitchRate() * Timer_Code.FRAMETIME) / 100;
#if BOB_LINUX
#endif
		if(deltahdg > maxdelta)
			deltahdg = maxdelta;
		if(-deltahdg > maxdelta)
			deltahdg = -maxdelta;

	MOD.Inst.I_Turn = (MOD.Inst.I_Turn + (Rowan2Rads(deltahdg) ) / Timer_Code.FRAMETIME)/2;
#if BOB_LINUX
	if (Status.size == AIRSTRUCSIZE)
	{
		extern void bdg_fatigue_tick(AirStrucPtr, float, int);
		bdg_fatigue_tick(AirStrucPtr(this), -1.0f, 0);
	}
#endif
	
	return(deltahdg);


}	

void AirStruc::WindCorrection()
{

}
Bool AirStruc::RollLevel (int reqdeltahdg)

{
		SWord	deltaroll;

		hdg = Angles(hdg-reqdeltahdg);
	 	deltaroll = classtype->maxrollrate * Timer_Code.FRAMETIME/ 100;
	 	if ( !(roll & ANGLES_180Deg))
		{
			deltaroll = -deltaroll;
		}
		roll =  roll + (Angles) deltaroll;
	
	 	if ( (roll & ANGLES_180Deg) == (deltaroll & ANGLES_180Deg ))
		{
			roll =ANGLES_0Deg;
			return(TRUE);
		}
		return(FALSE);

}

Bool formationitem::AutoCalcPitch ()

{
	SWord	reqdeltapitch, deltapitch;
	UWord	reqdeltapitch_pos;
	SWord	reqdeltapitch_sign;
	Bool	retval=FALSE;
 	reqdeltapitch = PitchIntercept - (SWord) pitch;
	Math_Lib.Pos (reqdeltapitch,reqdeltapitch_pos,reqdeltapitch_sign);

	SWord deselev = -16384;
	
	if (reqdeltapitch_pos < ANGLES_FifthDeg)
	{
 		pitch = PitchIntercept;
		retval=TRUE;
	}
	else
	{
		deltapitch = classtype->maxpitchrate * Timer_Code.FRAMETIME/ 100;

		AirStrucPtr ac = NULL;
		if(Status.size == AIRSTRUCSIZE)
		{
			ac = AirStrucPtr(this);
			if(		(ac->fly.leadflight == NULL)
				&&	(ac->movecode != AUTO_COMBAT)
				&&	(ac->movecode != AUTO_BOMB)
				&&	(ac->movecode != AUTO_LANDING)	 )
			{
				deltapitch /= 4;
				deselev    /= 4;								
			}
		}

		if (deltapitch > reqdeltapitch_pos)
		{
 			pitch = PitchIntercept;
			deselev = 0;
			retval=TRUE;
		}
		else if(reqdeltapitch_sign == Math_Lib.NEGATIVE)
		{
			deltapitch = -deltapitch;
			deselev	   = -deselev;
		}

		pitch += Angles(deltapitch);

		if((SWord(roll) < SWord(ANGLES_270Deg)) || (SWord(roll) > SWord(ANGLES_90Deg)))
			deselev = -deselev;

		if(ac)
			ac->fly.elevator = deselev;
	}
	
	return(retval);
}

Bool  AirStruc::AutoCalcPitch()
{
	Bool	retval;
	UWord	d1,d2,vel_in_10mph;

	retval = formationitem::AutoCalcPitch();

	fly.cpitch = pitch;
	return(retval);
}

void mobileitem::CalcXYZVel ()

{
	Float	sin_theta,cos_theta;
	Float	sin_hdg, cos_hdg;
	Float	fvel = Float(vel_);

	Math_Lib.high_sin_cos (pitch,sin_theta,cos_theta);

	vel_y = fvel * sin_theta;

	Float	velhori = fvel * cos_theta;

	Math_Lib.high_sin_cos (hdg, sin_hdg, cos_hdg);
	vel_x = velhori * sin_hdg;
	vel_z = velhori * cos_hdg;


}

void AirStruc::CalcXYZVel ()

{
	mobileitem::CalcXYZVel ();

}
SWord AirStruc::ReachedDesPos ()

{
	SLong	desrange;

	if (desposrange ==0)
	{
		if (Range>METRES500)		return (FALSE);
		desrange = (vel_ * Timer_Code.FRAMETIME) / 3000;
	}else
		desrange = desposrange;
	if (desrange > Range)
		return(TRUE);
	else
		return(FALSE);
}

void mobileitem::NewPosition ()
{
	SLong deltax, deltay, deltaz;
	deltax = (vel_x * Timer_Code.FRAMETIME) / 10000;
	deltay = (vel_y * Timer_Code.FRAMETIME) / 10000;
	deltaz = (vel_z * Timer_Code.FRAMETIME) / 10000;

	CalcNewPos (deltax,deltay,deltaz);

}

void AirStruc::NewPosition (bool withwind)
{
	SLong deltax, deltay, deltaz;
	deltax = (vel_x * Timer_Code.FRAMETIME) / 10000;
	deltay = (vel_y * Timer_Code.FRAMETIME) / 10000;
	deltaz = (vel_z * Timer_Code.FRAMETIME) / 10000;
	
	if(withwind)	CalcNewPosWithWind(deltax, deltay, deltaz, 0);
	else			MovingItem::CalcNewPos(deltax, deltay, deltaz);	
	
	if(((!currworld->vp) || (!currworld->vp->Accel())) && (fly.numinsag == 0))
	{
		if((movecode != AUTO_TAKEOFF) && (movecode != AUTO_LANDING))
		{
			ANGLES grndpitch=ANGLES_0Deg, grndroll=ANGLES_0Deg;
			Collide::Pos landed = _Collide.HaveWeLanded(*this, grndpitch, grndroll);

			if((landed != _Collide.NOTTOUCHED)
				&&	(	(this == Manual_Pilot.ControlledAC2)		
					 || !_DPlay.Implemented)	)					
			{
				if(landed ==  _Collide.LANDED_OK)
	 				AutoToGrndPitchRoll(grndroll,grndpitch);		
				else
				{
					World.Y = fly.pModel->GroundHeight;				
					roll = grndroll;
					pitch = grndpitch;

					Trans_Obj.LandedEffect(*this,landed);
					if (this == Manual_Pilot.ControlledAC2)
						GR_Quit3DNow=CRASHED_DEAD;					
				}													
			}
		}
		else
			if(((fly.pModel->FrameCount & 0x07) == 0) || ((movecode == AUTO_LANDING) && (ai.ManStep > 5) && (ai.ManStep < 11)))
				fly.pModel->GroundHeight = _Collide.GroundAltitude(World);
	}															
	
}

void AirStruc::RemoveFuelLeakage(weap_info weapinfo, SWord Xpos, UWord NFrames)
{
}
void AirStruc::FuelLeft (FP FuelRate)
{

	int usage = (FuelRate * 256 * classtype->fuelaboff);

	SWord i;
	SLong OldTotInt = 0;

	SWord NumTanks = 0;
	for(i = 0; i < 4; i++)
	{
		OldTotInt += fly.fuel_content[i];
		if((fly.use_this_tank[i]) && (fly.fuel_content[i]))
			NumTanks++;
	}

	for(i = 0; i < 4; i++)
		if((fly.use_this_tank[i]) && (fly.fuel_content[i]))
		{
			fly.fuel_content[i] -= usage / NumTanks;
			if(fly.fuel_content[i] < 0) 
				fly.fuel_content[i] = 0;
		}

	SLong TotInt = 0;
	for(i = 0; i < 4; i++)
		TotInt += fly.fuel_content[i];

	if(TotInt <= 0)
	{
		if((this == Persons2::PlayerGhostAC) || (this == Persons2::PlayerSeenAC))
			OverLay.CancelAccel();

		if(		((this != Persons2::PlayerGhostAC) && (this != Persons2::PlayerSeenAC))
			||	(Persons2::PlayerGhostAC->classtype->aerobaticfactor == AEROBATIC_LOW)	)
		{
			fly.thrustpercent = 0;
			if(movecode != AUTO_LANDING)
			{
				if(OldTotInt != 0)
				{
					AirStrucPtr buddy = FindABuddyWithPlayerGivenPriority();
					SLong DistHome = Distance3D(&ai.homebase->World);
					if(DistHome < 10 * (World.Y - ai.homebase->World.Y))
					{
						if (!fly.numinsag)
							BreakForm();

						if(buddy)
							_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_NOFUELGLIDE, MSG_BINGOFUEL, *this, NULL, buddy));
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_MAYDAY, MSG_BINGOFUEL, *this, NULL, *this));
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_CALLEE_NEARESTAIRFIELD, MSG_MAYDAYREPLY_X, VOICE_TOWER, ai.homebase, *this));

						SetUnfriendly(NULL);
						movecode = AUTO_LANDING;
						ai.ManStep = 0;
					}
					else
					{
						if(fly.numinsag)
							SAGDeathSequenceOverride(AUTOSAG_DEATHGLIDE);
						else
						{
							BreakForm();
							Manual_Pilot.DeathSequenceOverrideDiary(this, AUTO_DEATHGLIDE);
						}

						if(buddy)
							_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_NOFUELDITCH, MSG_BINGOFUEL, *this, NULL, buddy));
					}
				}
			}
		}
	}
	else if((this != Persons2::PlayerGhostAC) || (this != Persons2::PlayerSeenAC))
	{

		if((FuelShort(10 * 60 * 100)) && (ai.manoeuvre != MANOEUVRE_SCREWYOUGUYSIMGOINGHOME))
		{
			AirStrucPtr callee = FindGroupLeader();
			if(nationality == NAT_RAF)
				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_RAF_LOWFUEL, MSG_BINGOFUEL, *this, NULL, callee));
			else
				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_LW_LOWFUEL, MSG_BINGOFUEL, *this, NULL, callee));
			if(!callee->AcIsPlayer())
				callee->AiLeaderBingoInstructions();
		}
	}
}

void	AirStruc::ChainBingoMessage(bool atbingohurting)
{
	AirStrucPtr recipient=NULL;
	switch (position())
	{
	case 0:
		if (formpos)
			recipient=fly.leadflight;
	break;
	case 3:
	case 1:
		recipient=Leader();
	break;
	case 2:
		recipient=fly.leadelt();
	break;
	}
	if (!atbingohurting)
	{
		if (recipient && weap.reportedbingo)
		{
			if(nationality == NAT_RAF)
				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_RAF_LOWFUEL, MSG_BINGOFUEL, *this, *this, recipient));
			else
				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_LW_LOWFUEL, MSG_BINGOFUEL, *this, *this, recipient));
			recipient->ChainBingoMessage(atbingohurting);
		}
		weap.reportedbingo=TRUE;
	}
	else
	{
		if (recipient && weap.reportedbingohurting)
		{
			if(nationality == NAT_RAF)
				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_RAF_LOWFUEL, MSG_BINGOFUEL, *this, NULL, recipient));
			else
				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_LW_LOWFUEL, MSG_BINGOFUEL, *this, NULL, recipient));
			recipient->ChainBingoMessage(atbingohurting);
		}
		weap.reportedbingohurting=TRUE;
	}
}


void	AirStruc::AiLeaderBingoInstructions()
{
	AirStrucPtr buddy = PlayerInGroup();
	if (!buddy)
		buddy = FindBuddy();

	if((fly.leadflight) && (fly.leadflight->classtype->aerobaticfactor == AEROBATIC_LOW))
	{
		fly.leadflight = NULL;
		if(buddy)
			_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_LOWFUELRTBFORGETBOMBERS, MSG_BINGOFUEL, *this, NULL, buddy));
	}

	if(movecode == AUTO_COMBAT)
	{
		if(fly.numinsag)
		{
			movecode = AUTOSAG_FOLLOWWP;
			ai.manoeuvre = MANOEUVRE_SCREWYOUGUYSIMGOINGHOME;
			if(AirStrucPtr(ai.unfriendly)->ai.attacker == this)
				AirStrucPtr(ai.unfriendly)->ai.attacker = NULL;
			ai.unfriendly = NULL;
		}
		else
			for(AirStrucPtr ld = this; ld; ld = ld->fly.nextflight)
				for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
				{
					ac->waypoint = waypoint->FindWP(WPNAME_EscDisperse);
					if(ac->ai.unfriendly)
						ac->ACMAS().SelectNextDisengageManoeuvre();
					else
						ac->ai.manoeuvre = MANOEUVRE_SCREWYOUGUYSIMGOINGHOME;
				}
	}
	else

	if((ai.unfriendly) && (ai.unfriendly->Status.size == AIRSTRUCSIZE) && (AirStrucPtr(ai.unfriendly)->classtype->aerobaticfactor == AEROBATIC_LOW))
		if(buddy)
			_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_LOWFUELRTBFORGETBOMBERS, MSG_BINGOFUEL, *this, NULL, buddy));

}

extern int	 Count_SetFlightParams;
void AirStruc::SetFlightParams (bool dotimestuff)
{

	if (dotimestuff)
	{
		FP rpmfact = 0.005 * fly.thrustpercent + 0.5 * vel_ / classtype->maxvel;
		ULong targetrpm = rpmfact * classtype->maxrpm;

		if(targetrpm > fly.rpm)
		{
			fly.rpm += 10 * Timer_Code.FRAMETIME;
			if(fly.rpm > targetrpm) fly.rpm = targetrpm;
		}
		if(targetrpm < fly.rpm)
		{
			fly.rpm -= 10 * Timer_Code.FRAMETIME;
			if(fly.rpm < targetrpm) fly.rpm = targetrpm;
		}

		if(fly.numinsag == 0)
		{
			AircraftAnimData* adptr = (AircraftAnimData*)Anim;
			if(adptr)
			{
				adptr->acrpm = (3 * fly.rpm) / 5;
				adptr->acrpm1 = adptr->acrpm;

				SWord maxdelta = 2 * Timer_Code.FRAMETIME;
	
				SWord acroll = roll;
				if(acroll < 0)
					acroll = -acroll;
				if((acroll < ANGLES_90Deg) && (-acroll < fly.elevator))
					fly.elevator = -acroll;

				MODLIMIT(fly.elevator, 32767);
				SWord desval = -fly.elevator >> 8;
				SWord animval = SWord(SByte(adptr->acelevator));
				if(animval != desval)
				{
					if((desval > animval - maxdelta) && (desval < animval + maxdelta))
						animval = desval;
					else
						if(desval > animval)
							animval += maxdelta;
						else
							animval -= maxdelta;
					adptr->acelevator = animval;
				}

				MODLIMIT(fly.aileron, 32767);
				desval = -fly.aileron >> 8;
				animval = SWord(SByte(adptr->acaileronl));
				if(animval != desval)
				{
					if((desval > animval - maxdelta) && (desval < animval + maxdelta))
						animval = desval;
					else
						if(desval > animval)
							animval += maxdelta;
						else
							animval -= maxdelta;
					adptr->acaileronl = animval;
					adptr->acaileronr = -adptr->acaileronl;
				}

				MODLIMIT(fly.rudder, 32767);
				desval = fly.rudder >> 8;
				animval = SWord(SByte(adptr->acrudder));
				if(animval != desval)
				{
					if((desval > animval - maxdelta) && (desval < animval + maxdelta))
						animval = desval;
					else
						if(desval > animval)
							animval += maxdelta;
						else
							animval -= maxdelta;
					adptr->acrudder = animval;
				}

			}
		}
		else
		{
			SimpleAircraftAnimData* adptr = (SimpleAircraftAnimData*)Anim;
			if(adptr)
				adptr->acrpm = (3 * fly.rpm) / 5;
		}

		if(!(fly.pModel->FrameCount & EVERY256cs))
		{
			{
				MissManCampSky().Ambient (World.Y, 
			 				 	fly.pModel->AmbDensity,
							 	fly.pModel->AmbTemp,
								 fly.pModel->AmbPres);
			}

			if(classtype->aerobaticfactor == AEROBATIC_LOW)
			{
				if(movecode == AUTO_TAKEOFF)
				{
					if(vel_ > 0)
						fly.thrustpercent = 100;
					else
						fly.thrustpercent = 10;
				}
				else if(movecode == AUTO_LANDING)
				{
					if(vel_ > 0)
						fly.thrustpercent = 10;
					else
						fly.thrustpercent = 0;
				}
				else
				{
					if(SWord(pitch) > SWord(ANGLES_1Deg))
						fly.thrustpercent = 90;
					else if(SWord(pitch) < SWord(ANGLES_359Deg))
						fly.thrustpercent = 10;
					else
						fly.thrustpercent = 75;
				}
			}
			else
			{
				if(movecode != AUTO_COMBAT)
				{
					FP tp = 90;
					if(pitch < ANGLES_2_5Deg)
					{
						tp = 0.95 * FP(vel_) / FP(CalcMaxVelSL());
						tp = 100.0 * tp * tp * tp;
					}
					MODMAXMIN(tp, 0, 90);
					fly.thrustpercent = tp;
				}
				FP FuelUsageRate = fly.thrustpercent * 0.01;

				if(classtype->version == 2)
					FuelUsageRate *= 0.65;	

				fly.pModel->SetFuelTank(this, false);
				FuelLeft(FuelUsageRate);
			}
		}
		fly.pModel->FrameCount++;
	}
}	

void	AirStruc::LeaderBreakOff ()
{

}

void AirStruc::SetManualFlightParams ()
{
	SetControlSurfaces();
	bool inaccel = false;
	if((MobileItem::currworld->vp != NULL) && (MobileItem::currworld->vp->Accel()))
		inaccel = true;

	if((!inaccel) && (fly.pModel))
	{
		fly.rpm = fly.pModel->Inst.I_EngineRpm0;
		fly.rpm1 = fly.pModel->Inst.I_EngineRpm1;
	}
	else
		SetRpm ();
}

void formationitem::SetManoeuvreTime (UWord	time)
{
 manoeuvretime=time;
#if defined(BOB_LINUX)
 { static const int t_ = getenv("BOB_TRACE_MT") ? atoi(getenv("BOB_TRACE_MT")) : 0; if (t_ && int(uniqueID.count) == t_) fprintf(stderr, "[mt] set %d from %p\n", int(time), __builtin_return_address(0)); }
#endif
}

SWord formationitem::TimeLeft ()

{
	SLong tmp=manoeuvretime-Timer_Code.FRAMETIME;
#if defined(BOB_LINUX)
 { static const int t_ = getenv("BOB_TRACE_MT") ? atoi(getenv("BOB_TRACE_MT")) : 0; if (t_ && int(uniqueID.count) == t_) fprintf(stderr, "[mt] left mt=%d ft=%d tmp=%ld\n", int(manoeuvretime), int(Timer_Code.FRAMETIME), long(tmp)); }
#endif
	if (tmp <0)
	{
		manoeuvretime = 0;
		return (FALSE);
	}else
	{
		manoeuvretime =tmp;
		return (manoeuvretime);
	}


}

SWord AirStruc::RequiredDRoll (SWord reqdeltahdg)

{
	SWord	reqroll;

	reqroll = FindRequiredRoll (reqdeltahdg, RequiredBankData);

	return (RequiredDRollSub(reqroll));
}

SWord AirStruc::RequiredDRollSub (SWord reqroll)
{
	SWord	deltaroll,reqdeltaroll;
	UWord	reqdeltaroll_pos;
	SWord	reqdeltaroll_sign;

	reqdeltaroll = (SWord) ((Angles)reqroll - roll);
	Math_Lib.Pos (reqdeltaroll,reqdeltaroll_pos,reqdeltaroll_sign);

	deltaroll = (Angles)classtype->maxrollrate * Timer_Code.FRAMETIME/100;

	fly.aileron = 32767;

	if(		(Status.size == AIRSTRUCSIZE)
		&&	(AirStrucPtr(this)->fly.leadflight == NULL)
		&&	(AirStrucPtr(this)->movecode != AUTO_COMBAT)
		&&	(AirStrucPtr(this)->movecode != AUTO_BOMB)
		&&	(AirStrucPtr(this)->movecode != AUTO_LANDING)	 )
	{
		deltaroll /= 4;
		fly.aileron /= 4;
	}
	else if((movecode == AUTO_COMBAT) && (!fly.numinsag))
	{
		AircraftAnimData* adptr = (AircraftAnimData*) Anim;
		FP damage = FP(adptr->LEFTWINGOUT + adptr->LEFTWINGIN + adptr->RIGHTWINGIN + adptr->RIGHTWINGOUT) * (1.0 / 1024.0);
#if BOB_LINUX
		extern float bdg_roll_capacity(AirStrucPtr);
		deltaroll = FP(deltaroll) * (1.0 - damage) * bdg_roll_capacity(AirStrucPtr(this));
#else
		deltaroll = FP(deltaroll) * (1.0 - damage);
#endif
	}

	if (deltaroll > reqdeltaroll_pos)
	{
		deltaroll = reqdeltaroll_pos;
		fly.aileron = 0;
	}
#if BOB_LINUX
	if ((movecode == AUTO_COMBAT) && (Status.size == AIRSTRUCSIZE) && classtype->maxrollrate)
	{ extern void bdg_fatigue_roll(AirStrucPtr, float); bdg_fatigue_roll(AirStrucPtr(this), float(deltaroll) * 100.0f / (float(classtype->maxrollrate) * Timer_Code.FRAMETIME)); }
#endif

	if (reqdeltaroll_sign == MathLib::NEGATIVE)
	{
		deltaroll	 = -deltaroll;
		fly.aileron  = -fly.aileron;
	}

	return (deltaroll);
}

SWord AirStruc::FindRequiredRoll (SWord reqdeltahdg, RequiredBankDataElement* rolldata)

{

	UWord	reqdeltahdg_pos;
	SWord	reqdeltahdg_sign;
	SWord	reqrolllower,reqrollupper;
	SWord	reqhdglower,reqhdgupper;
	SWord	reqroll;

	Math_Lib.Pos (reqdeltahdg,reqdeltahdg_pos,reqdeltahdg_sign);

	if (reqdeltahdg_pos == ANGLES_180Deg)
	{
		reqroll = MAXROLL;
	}else
	{
		reqrollupper = 0;
		reqhdgupper = 0;
		reqrolllower = reqrollupper;
		reqhdglower = reqhdgupper;
		while (rolldata->hdg < (Angles)reqdeltahdg_pos)
		{
			reqrolllower = reqrollupper;
			reqhdglower = reqhdgupper;
			rolldata++;
				reqrollupper = (ANGLES)rolldata->roll;
			reqhdgupper = (ANGLES)rolldata->hdg; 
		}
		if (reqhdgupper - reqhdglower == 0)
		{
			reqroll = reqrolllower;
		}else
		{
			reqroll = reqrolllower + (reqrollupper - reqrolllower)
					* (reqdeltahdg_pos - reqhdglower) / (reqhdgupper - reqhdglower);
		}

	}
	if	(reqdeltahdg_sign == MathLib::POSITIVE)
	{
		reqroll = -reqroll;
	}
	return (reqroll);
}
void MovingItem::CalcNewPos(SLong deltax,SLong deltay,SLong deltaz)

{


	World.X += deltax;
  	World.Y += deltay;
	World.Z += deltaz;
	uniqueID.changed = TRUE;

}

void AirStruc::CalcNewPosWithWind(SLong deltax,SLong deltay,SLong deltaz,SLong groundlevel)

{

	SLong wx, wy, wz;	
	MissManCampSky().GetWind(World.Y, wx, wy, wz);

	deltax += (wx * Timer_Code.FRAMETIME) / 10000;
	deltay += (wy * Timer_Code.FRAMETIME) / 10000;
	deltaz += (wz * Timer_Code.FRAMETIME) / 10000;

	MovingItem::CalcNewPos(deltax, deltay, deltaz);
}

void	AirStruc::SetControlSurfaces ()
{
	UWord	elevator_pos;
	SWord	elevator_sign;
	SWord	deltaelevator;
	UWord	aileron_pos;
	SWord	aileron_sign;
	SWord	deltaaileron;
	SWord	deltarudder;

SLong const ELEVATORSTEPSIZE = MAXELEVATOR/8; 

	AircraftAnimData *adptr = (AircraftAnimData *)Anim;
	if (adptr)
	{

	}
}

void AirStruc::SetRpm ()
{

	SLong	reqrpm;

	if (fly.thrustpercent <2)
	{
		if (vel_ > 90000)
		{
			reqrpm = classtype->freerpm;
		}else
		{
			reqrpm = 0;
		}
	}else
	{
		reqrpm = fly.thrustpercent * (classtype->maxrpm - classtype->minrpm)/100;
		reqrpm = classtype->minrpm + reqrpm * reqrpm /
				(classtype->maxrpm - classtype->minrpm);
		reqrpm = reqrpm
				-  (SWord) pitch *  (classtype->maxdiverpm - classtype->maxrpm)
				/	(ANGLES_60Deg);
	}

	if (fly.rpm > reqrpm)
	{
		fly.rpm -= Timer_Code.FRAMETIME;
	}else
	{
			fly.rpm += Timer_Code.FRAMETIME;
	}
}

Bool	AirStruc::IsHealthyMovecode(ULong&	themovecode)
{
	Bool	retval = FALSE;
	themovecode = 0xFFFFFFFF;

	if (Status.size >= MOBILESIZE)
	{
		if (!_Replay.Playback || this!=Persons2::PlayerSeenAC)
		{
			themovecode = movecode;
			if (SHAPESTUFF.GetShapePtr(shape)->AnimDataSize == AIRCRAFTANIM)
			{
				if (	(movecode != AUTO_NOPPILOT)
					&&	(movecode != AUTO_HITWATER)
					&&	(movecode != AUTO_CRASHROLL)
					&&	(movecode != AUTO_CRASHSKID)
					&&	(movecode != AUTO_SPIRAL2GROUND)
					&&	(movecode != AUTO_DEATHSEQUENCE)	
					&&	(movecode != AUTO_DEATHGLIDE)	
					&&	(movecode != AUTO_CRASHTUMBLE)
					&&	(movecode != AUTO_CRASHONEWHEEL)
					&&	(movecode != AUTO_CRASHNOSE)
					&&	(movecode != AUTO_CRASHFLIP)	)
					retval = TRUE;
			}
		}
		else
		{
			themovecode = _Replay.ReplayDeathMode;
			if (	(themovecode == RDEATH_NULL)
				&&	(SHAPESTUFF.GetShapePtr(shape)->AnimDataSize == AIRCRAFTANIM)	)
				retval = TRUE;
		}
	}

	return(retval);
}

void	AirStruc::SetWeaponForce(SLong	mass, SLong	velocity, SLong	delay)
{
	if (mass)
	{
		FP force = FP(mass) * FP(velocity) / FP(delay);

		force *= 0.0000001;

		weap.weapforce = -force;
	}
	else
		weap.weapforce = 0;
}

SLong AirStruc::CalcBestClimbSpeed()
{
	Bool	retval = FALSE;
	
	SLong Height = World.Y;

	if(Height < 0)       Height = 0;
	if(Height > 2000000) Height = 2000000;
	
	SWord h = Height * 0.00001;
	SLong v1, v2;
	v1 = classtype->bestclimbspeed[h];
	v2 = classtype->bestclimbspeed[h+1];
	FP ClimbVel = v1 + (Height - 100000.0 * h) / 100000.0 * (v2 - v1);

	ClimbVel = (ClimbVel * 98) / 100;

	return(ClimbVel);
}

SWord AirStruc::CalcBestClimbPitch()
{
	SLong Height = World.Y;

	if(Height < 0)       Height = 0;
	if(Height > 2000000) Height = 2000000;
	
	SWord h = Height * 0.00001;
	SWord p1, p2;
	p1 = classtype->bestclimbang[h];
	p2 = classtype->bestclimbang[h+1];
	FP ClimbPitch = p1 + (Height - 100000.0 * h) * (p2 - p1) / 100000.0;

	{
		SLong StoresDrag = weap.left.drag + weap.centre.drag + weap.right.drag;

		ClimbPitch =  (ClimbPitch * (9000 - StoresDrag)) / 9000;
		ClimbPitch -= StoresDrag / 10;
	}

	ClimbPitch = (ClimbPitch * 90) / 100;	

	if(ClimbPitch > ANGLES_0Deg)
		return(ClimbPitch);
	else
		return(0);
}

SLong AirStruc::CalcMaxVelDive()
{
	SLong Height = World.Y;

	if(Height < 0) Height = 0;
	if(Height > 2000000) Height = 2000000;

	SLong MaxVelDive;

	if(Height < 1100000)
		MaxVelDive = classtype->maxveldive_0km + Height * 
					(classtype->maxveldive_11km - classtype->maxveldive_0km) / 1100000;
	else
		MaxVelDive = classtype->maxveldive_11km + (Height - 1100000) *
					(classtype->maxveldive_20km - classtype->maxveldive_11km) / 900000;
	
	return(MaxVelDive);
}

SLong AirStruc::CalcMaxVelSL()
{
	{ static int s2 = -1; if (s2 < 0) { s2 = 1; if (getenv("BOB_HIST_SPIT2")) {
	    PlaneType* a1 = (PlaneType*)Plane_Type_Translate[PT_SPIT_A]; PlaneType* a2 = (PlaneType*)Plane_Type_Translate[PT_SPIT_B];
	    int o_mv = a2->maxvel, o_pk = a2->maxvelsl[6];
	    for (int k = 0; k < 21; k++) if (a2->maxvelsl[k] < a1->maxvelsl[k]) a2->maxvelsl[k] = a1->maxvelsl[k];
	    if (a2->maxvel < a1->maxvel) a2->maxvel = a1->maxvel;
	    if (getenv("BOB_TRACE_ELEMENT")) { PlaneType* h1 = (PlaneType*)Plane_Type_Translate[PT_HURR_A]; fprintf(stderr, "[hist] SPITFIRE2 maxvel %d->%d, maxvelsl[6km] %d->%d km/h %.0f->%.0f; HURRICANE1 maxvelsl[5km]=%d*0.955 = %.0f km/h, [6km]=%d*0.955 = %.0f km/h\n", o_mv, int(a2->maxvel), o_pk, int(a2->maxvelsl[6]), o_pk * 3.6e-4, a2->maxvelsl[6] * 3.6e-4, int(h1->maxvelsl[5]), h1->maxvelsl[5] * 3.6e-4 * 0.955, int(h1->maxvelsl[6]), h1->maxvelsl[6] * 3.6e-4 * 0.955); }
	  } } }
	Bool	retval = FALSE;
	
	SLong Height = World.Y;

	if(Height < 0)       Height = 0;
	if(Height > 2000000) Height = 2000000;
	
	SLong h = Height / 100000;
	SLong v1, v2;
	v1 = classtype->maxvelsl[h];
	v2 = classtype->maxvelsl[h+1];
	FP maxvel = v1 + (Height - 100000.0 * h) / 100000.0 * (v2 - v1);
	{ static int hs = -1; if (hs < 0) hs = (getenv("BOB_HIST_SPEED") && getenv("BOB_HIST_SPEED")[0] == '0') ? 0 : 1;
	  if (hs && classtype->visible == HURR) maxvel *= 0.955; }

	return(maxvel);
}

Bool AirStruc::CalcVelAlt ()

{
	SLong	reqvel=0;
	if (waypoint)
		if (waypoint->ETA && waypoint->ETA==ai.DesEta())
			reqvel=ai.DesVel();
		else
		if (waypoint->_vel)
		 	reqvel =  waypoint->_vel;
	return CalcVelAlt (reqvel);
}

Bool AirStruc::CalcVelAlt (SLong reqvel)
{
	SLong LocalMaxVelSL = CalcMaxVelSL();
	SLong MaxVel = LocalMaxVelSL;

	if (!reqvel)
		reqvel = LocalMaxVelSL * 0.85;

	if((SWord)pitch == 0) 
		MaxVel = LocalMaxVelSL;
	else
	if (((SWord)pitch) > ANGLES_0Deg)
	{
		SLong LocalBestClimbSpeed = CalcBestClimbSpeed();
		SLong LocalBestClimbPitch = CalcBestClimbPitch();

		FP PitchRatio;
		if(LocalBestClimbPitch > 0)
		{
			PitchRatio =  (SWord)pitch;
			PitchRatio /= LocalBestClimbPitch;
			PitchRatio *= PitchRatio;
			if(PitchRatio > 1.0) PitchRatio = 1.0;
			MaxVel = LocalMaxVelSL + PitchRatio * (LocalBestClimbSpeed - LocalMaxVelSL);
		}
		else MaxVel = LocalBestClimbSpeed;
	}
	else
	{
		SLong LocalMaxVelDive = CalcMaxVelDive();

		FP fPitch = 1.0 - FP(-pitch) / 16384.0;
		fPitch = 1 - fPitch * fPitch * fPitch;

		MaxVel = LocalMaxVelSL + SLong(fPitch * FP(LocalMaxVelDive - LocalMaxVelSL));
	}
	if (slowdownleader)
		if (formpos&InWingMAX)
			MaxVel = (MaxVel * 95) / 100;
		else
			MaxVel = (MaxVel * 90) / 100;
	
	slowdownleader = FALSE;
		
	if (reqvel > MaxVel)
	 	reqvel = MaxVel;

	if (reqvel < classtype->minvel)
	 	reqvel = classtype->minvel;

	if(vel_ == reqvel)
		return(TRUE);

	SLong oldvel = vel_;
	SLong accel  = CalcAccel(reqvel);
	AddAccel2Vel(accel);
	if(	   ((oldvel < reqvel) && (vel_ > reqvel))
		|| ((oldvel > reqvel) && (vel_ < reqvel)) )
	{
		vel_ = reqvel;
		return(TRUE);
	}
	else return(FALSE);
}

SLong AirStruc::CalcAccel(SLong reqvel)
{
	SLong retval = 0;	
	if(reqvel < 0) return 0;

	FP fMass = classtype->weightempty; 
	for(SWord i = 0; i < 4; i++)
			fMass += fly.fuel_content[i] * 0.001;
		fMass += (weap.left.mass + weap.centre.mass + weap.right.mass) * 0.001;
	fMass = classtype->weightempty / fMass;

	FP fPower = 2.0 * (classtype->abs_ceiling - World.Y) / classtype->abs_ceiling;
	MODMAXMIN(fPower, 0, 1);

	FP maxvel = CalcMaxVelSL();
	FP fVel = vel_;
	if(fVel < 300000)
		fVel = 300000;
	if(vel_ < reqvel)
		fVel = 1.0 / fVel - FP(vel_) * FP(vel_) / (maxvel * maxvel * maxvel);
	else
		fVel =      -1.25 * FP(vel_) * FP(vel_) / (maxvel * maxvel * maxvel);

	FP accel = classtype->maxaccel * 300000.0 * fMass * fPower * fVel;

	if((pitch != 0) && (vel_))
		accel -= (9806.5 * vel_y) / vel_;

	if(		(vel_ < reqvel) && (accel > 0)
		||	(vel_ > reqvel) && (accel < 0)	)
		retval = (SLong)accel;

	return retval;
}

void AirStruc::AddAccel2Vel(SLong Accel)
{
	vel_ += Accel * Timer_Code.FRAMETIME / 10;

}

Bool AirStruc::CalcHdgRollLimited ()
{
	return CalcHdgRoll();
	SWord	reqdeltahdg;

	if (Save_Data.flightdifficulty [FD_WINDEFFECTS])
				WindCorrection();
	reqdeltahdg = 	(SWord) (hdg - HdgIntercept);
	return	 CalcHdgRollLimited(reqdeltahdg);
}

Bool AirStruc::CalcHdgRollLimited (SWord reqdeltahdg)
{
	return CalcHdgRoll(reqdeltahdg);

	SWord	deltaroll,currroll,tanroll;
	UWord	reqdeltahdg_pos;
	SWord	reqdeltahdg_sign;
	SLong	deltahdg;
	UWord	deltahdg_pos;
	SWord	deltahdg_sign;
	Bool	retval=FALSE;
	Math_Lib.Pos ((SWord) reqdeltahdg, reqdeltahdg_pos,reqdeltahdg_sign);
	if ((Angles)reqdeltahdg_pos <(ANGLES)ANGLES_ThirdDeg)
	{
		retval=RollLevel (reqdeltahdg);
	}else
	{
		SWord	reqroll;

		reqroll = FindRequiredRoll (reqdeltahdg, RequiredBankData);

		if((SWord)pitch > 0)
		{
			SWord RollLimit;
			
			FP n1 = 1 - 0.7857 * World.Y / classtype->abs_ceiling;
			FP BestPitch = CalcBestClimbPitch();
			FP n2 = (SWord)pitch / BestPitch;
			n2 *= n2;
			n2 = 1 - 0.5 * n2;
			RollLimit = 12743 * n1 * n2;
			if(RollLimit < 1365) RollLimit = 1365;

			SWord reqroll_sign;
			UWord reqroll_pos;
			Math_Lib.Pos (reqroll, reqroll_pos, reqroll_sign);
		
			if(reqroll_pos > RollLimit)
			{
				if(reqroll_sign == -1) reqroll = -RollLimit;
				if(reqroll_sign ==  1) reqroll =  RollLimit;
			}
		}

		deltaroll = RequiredDRollSub(reqroll);

		roll	 += (Angles) deltaroll;
		deltahdg = CalcHdg();
		Math_Lib.Pos ((SWord) deltahdg, deltahdg_pos,deltahdg_sign);
		if (deltahdg_pos <reqdeltahdg_pos)
		{
			hdg =  hdg + (Angles) deltahdg; 
		}else
		{
			retval=RollLevel (reqdeltahdg);
		}
	}
	if((this != Persons2::PlayerSeenAC) && (this != Persons2::PlayerGhostAC))
		fly.aileron = -MAXAILERON * reqdeltahdg/ANGLES_20Deg;
	return(retval);
}

void	AirStruc::SetMaccaVels()
{
	FPMATRIX	mat;
	SWord		tmphdg = -hdg;
	ANGLES		thePitch = pitch;
	ANGLES		theHdg = (Angles) tmphdg;
	Float		x,y,z;
	Float		mulfrac = 1.0 / 32768.0;
	Float		sina,cosa;

	mat.L11 = 1;
	mat.L12	= 0;
	mat.L13 = 0;
	mat.L21 = 0;
	mat.L22 = 1;
	mat.L23 = 0;
	mat.L31 = 0;
	mat.L32 = 0;
	mat.L33 = 1;

	if (theHdg)
	{
		Math_Lib.high_sin_cos(theHdg,sina,cosa);

		x = (mat.L11 * cosa) + (mat.L31 * sina);
		y = (mat.L12 * cosa) + (mat.L32 * sina);
		z = (mat.L13 * cosa) + (mat.L33 * sina);

		mat.L31 = (mat.L31 * cosa) - (mat.L11 * sina);
		mat.L32 = (mat.L32 * cosa) - (mat.L12 * sina);
		mat.L33 = (mat.L33 * cosa) - (mat.L13 * sina);

		mat.L11 = x;
		mat.L12 = y;
		mat.L13 = z;
	}

	Math_Lib.high_sin_cos(thePitch,sina,cosa);
	if (thePitch)
	{

		x = (mat.L31 * cosa) + (mat.L21 * sina);
		y = (mat.L32 * cosa) + (mat.L22 * sina);
		z = (mat.L33 * cosa) + (mat.L23 * sina);

		mat.L21 = (mat.L21 * cosa) - (mat.L31 * sina);
		mat.L22 = (mat.L22 * cosa) - (mat.L32 * sina);
		mat.L23 = (mat.L23 * cosa) - (mat.L33 * sina);

		mat.L31 = x;
		mat.L32 = y;
		mat.L33 = z;
	}

	Float	xx = mat.L31;
	Float	yy = mat.L32;
	Float	zz = mat.L33;
	Float	maxpoo;

	maxpoo = xx*xx;
	maxpoo += yy*yy;
	maxpoo += zz*zz;

	double mag = (double) maxpoo;
#if defined(BOB_LINUX)
	mag = __builtin_sqrt(mag);
#else
	_asm
	{
		fld mag;
		fsqrt;
		fstp mag;
	}
#endif

	maxpoo = 1.0 / mag;

	xx *= maxpoo;
	yy *= maxpoo;
	zz *= maxpoo;

	xx *= Float(vel_);
	yy *= Float(vel_);
	zz *= Float(vel_);

	vel_x = SLong(xx);
	vel_y = SLong(yy);
	vel_z = SLong(zz);

}

Bool AirStruc::CheckForWeapon(UByte ltype)
{
	if (Anim != NULL)
	{
		MoveGunAnimData*	adptr = (MoveGunAnimData*) Anim;
		WeapAnimData*	weapon;
		int				index;

		if((fly.numinsag) && (ltype == LT_BULLET))
			return(TRUE);

		for (index=0; index < adptr->nolaunchers ; index++)
		{
			weapon = &adptr->weaponlaunchers[index];
			if (	weapon
				&& ((weapon->LauncherType & LT_MASK) == (ltype & LT_MASK))
				&&	(weapon->LoadedStores > 0))
				return TRUE;
		}
	}

	return FALSE;
}

Bool AirStruc::CheckForAnyWeapon()
{
	Bool retval = FALSE;
	if (Anim != NULL)
	{
		if(fly.numinsag)
		{
			retval = TRUE;
		}
		else
		{
			MoveGunAnimData*	adptr = (MoveGunAnimData*) Anim;
			WeapAnimData*	weapon;
			int				index;

			for (index=0; index < adptr->nolaunchers; index++)
			{
				weapon = &adptr->weaponlaunchers[index];
				if ((weapon) && (weapon->LoadedStores > 0))
				{
					switch (weapon->LauncherType & LT_MASK)
					{
					case LT_BULLET:
					case LT_BOMB:
					case LT_ROCKET:
						retval = TRUE;
						break;
					}
				}
			}
		}
	}

	return retval;
}

Bool AirStruc::ChooseAWeapon()
{
	Bool RetVal = FALSE;
	if(CheckForWeapon(LT_BOMB))
	{
		weap.weapontype = LT_BOMB;
		RetVal = TRUE;
	}
	else if(CheckForWeapon(LT_ROCKET))
	{
		weap.weapontype = LT_ROCKET;
		RetVal = TRUE;
	}
	else if(CheckForWeapon(LT_BULLET))
	{
		weap.weapontype = LT_BULLET;
		RetVal = TRUE;
	}
	return(RetVal);
}

Bool AirStruc::CarryingNapalm()
{
	AircraftAnimData*	adptr = (AircraftAnimData*) Anim;
	WeapAnimData*	weapon;
	int				index;

	for (index=0; index < 8; index++)
	{
		weapon = &adptr->weaponlaunchers[index];
		if (	weapon
			&& ((weapon->LauncherType & LT_MASK) == (LT_BOMB & LT_MASK))
			&&	(weapon->LoadedStores > 0))
			if(weapon->LauncherType == LT_NAPALM) return TRUE;
	}

	return FALSE;
}

Bool AirStruc::SelectBombTarget(Bool NewTarg)
{
	Bool RetVal = FALSE;
	return RetVal;
}

Bool AirStruc::AnyoneInPhaseN(char PhaseNum)
{
 	Bool retval = FALSE;
	AirStrucPtr grplead = FindGroupLeader();

	for(AirStrucPtr lead = grplead; (lead) && (!retval); lead = lead->fly.nextflight)
		for(AirStrucPtr foll = lead; (foll) && (!retval); foll = foll->Follower())
			if(foll->ai.ManStep == PhaseNum)
				retval = TRUE;

	return(retval);
}

Bool AirStruc::IsThisBombLeader()
{
 	if(formpos == 0)
		return(TRUE);	
	else
	{
		if((waypoint) && (waypoint->skipunder))
			if(uniqueID.count == waypoint->skipunder)
				return(TRUE);
	}
	return(FALSE);
}

bool AirStruc::IsLocalLeader()
{
	int flightpos = position();
	char localduty = duty;
	switch (localduty)
	{
	case	PACK_AM_RECON:
		break;
	case	PACK_AM_DIVEBOMB:
		return (true);
	case	PACK_AM_LEVELBOMB:
		if(IsThisBombLeader())	
			return(true);
		else
			return(false);
	case	PACK_AM_CHAINBOMB:
		if(flightpos==0)
			return(true);
		else
			return(false);
	}
	return(true);
}	
	
UWord AirStruc::CountGroup()
{
 	UWord NumAC = 0;
	AirStrucPtr grplead = FindGroupLeader();

	for (AirStrucPtr lead = grplead;lead;lead=lead->fly.nextflight)
		for (AirStrucPtr foll=lead;foll;foll=foll->Follower())
			NumAC++;

	return(NumAC);
}

COORDS3D* AirStruc::RotateToHdg(COORDS3D GlobDelta, COORDS3D& LocalDelta, ANGLES Heading)
{
	Float SinHdg, CosHdg;
	Math_Lib.high_sin_cos (Heading, SinHdg, CosHdg);
	FP DX = CosHdg * FP(GlobDelta.X) - SinHdg * FP(GlobDelta.Z);
	FP DZ = CosHdg * FP(GlobDelta.Z) + SinHdg * FP(GlobDelta.X);

	LocalDelta.X = SLong(DX);
	LocalDelta.Y = GlobDelta.Y;
	LocalDelta.Z = SLong(DZ);
	return(&LocalDelta);
}

UniqueID AirStruc::FindLeadUID()
{
	if((waypoint) && (waypoint->skipunder))
		return(waypoint->skipunder);

	AirStrucPtr GrpLead = FindGroupLeader();
		return(GrpLead->uniqueID.count);

}

void AirStruc::WindTrackCorrection(SLong Vel, SWord DesHdg, SWord DesPitch, SLong& dVel, SWord& dHdg, SWord& dPitch)
{
	SWord WindHdg;
	SLong WindVel;
	MissManCampSky().GetWindDirVel(World.Y, WindHdg, WindVel);
	if(!WindVel)
	{
		dHdg   = 0;
		dPitch = 0;
		dVel   = 0;
		return;
	}

	Float vel     = Vel;
	Float windvel = WindVel;
	SWord DeltaHdg = DesHdg - WindHdg + ANGLES_180Deg;
	
	Float sindhdg, cosdhdg;
	Math_Lib.high_sin_cos((Angles)DeltaHdg, sindhdg, cosdhdg);
	
	Float sinpitch, cospitch;
	Math_Lib.high_sin_cos((Angles)DesPitch, sinpitch, cospitch);

	Float NewVelHori = (vel * cospitch) + (windvel * cosdhdg);
	FP HdgCorr = WindVel * sindhdg / (NewVelHori * FPIE);

	FP PitchCorr = 10429.0 * windvel * sinpitch * cosdhdg / vel;

	FP VelCorr = windvel * cosdhdg * cospitch;

	dHdg   = HdgCorr;
	dPitch = PitchCorr;
	dVel   = VelCorr;
}

void AirStruc::WindBulletDrift(SLong Vel, SWord DesHdg, SWord DesPitch, SLong& dVel, SWord& dHdg, SWord& dPitch)
{
	SWord dhdg, dpitch;
	WindTrackCorrection(Vel, DesHdg, DesPitch, dVel, dhdg, dpitch);

	dHdg   = -dhdg;
	dPitch = -dpitch;
}

void AirStruc::CalcBulletVel(SLong MuzVel, SWord &Hdg, SWord &Pitch, SLong &BullVel)
{
	SWord dHdg, dPitch;
	SLong dVel;
	SLong bullvel   = vel_ + MuzVel;
	SWord bullhdg   = hdg;
	SWord bullpitch = pitch;
	WindBulletDrift(bullvel, hdg, pitch, dVel, dHdg, dPitch);
		
	bullvel   += dVel;
	bullhdg   += dHdg;
	bullpitch += dPitch;

	if(bullpitch > ANGLES_90Deg)
	{
		bullpitch =  ANGLES_180Deg - bullpitch;
		bullhdg   += ANGLES_180Deg;
	}
	if(-bullpitch > ANGLES_90Deg)
	{
		bullpitch = -ANGLES_180Deg - bullpitch;
		bullhdg   += ANGLES_180Deg;
	}

	BullVel = bullvel;
	Hdg     = bullhdg;
	Pitch   = bullpitch;
}

extern "C" void bob_sortie_fire(AirStruc*);
void AirStruc::CalcBulletVel(SLong MuzVel, SLong posx, SLong posy, SLong posz, SLong& vx, SLong& vy, SLong& vz)
{
	bob_sortie_fire(this);
	const FP CONVERGENCE = 22500;
	FP muzvel = MuzVel;
	Float sinh, cosh, sinp, cosp;
	Math_Lib.high_sin_cos(hdg, sinh, cosh);
	Math_Lib.high_sin_cos(pitch, sinp, cosp);

	SLong wx, wy, wz;
	MissManCampSky().GetWind(World.Y, wx, wy, wz);
	
	FP velx = muzvel * ((World.X + CONVERGENCE * cosp * sinh) - FP(posx)) / CONVERGENCE + vel_x + wx;
	FP vely = muzvel * ((World.Y + CONVERGENCE * sinp       ) - FP(posy)) / CONVERGENCE + vel_y + wy;
	FP velz = muzvel * ((World.Z + CONVERGENCE * cosp * cosh) - FP(posz)) / CONVERGENCE + vel_z + wz;

	vx = velx;	vy = vely;	vz = velz;
}

void MoveAirStruc::UpdateDeathTime(UWord	deadTimeOut, bool	launchTransient)
{
	if (fly.pModel->CrashTime < DEADTIMEOUT_RECYCLE)
	{
		fly.pModel->CrashTime += Timer_Code.FRAMETIME;

		if (	(this != Persons2::PlayerSeenAC)
			&&	(fly.pModel->CrashTime > deadTimeOut)	)
		{
			fly.pModel->CrashTime = DEADTIMEOUT_RECYCLE;

			MinAnimData*	mad = (MinAnimData*)Anim;
			if ((mad->itemstate != DEAD) && !mad->IsInvisible)
			{
				movecode = AUTO_NOPPILOT;
				if (launchTransient)
				{
					WorldStuff*	world = mobileitem::currworld;

					Trans_Obj.LaunchACTransient((mobileitem*)*this,classtype->SAGsubshape,*world);
				}
				else
				{
					vel_x = vel_y = vel_z = vel_ = 0;

					mad->itemstate = DEAD;
					mad->IsInvisible = 1;
					if (	Trans_Obj.View_Object
						&&	(Trans_Obj.View_Object->trackeditem2 == this)	)
						Trans_Obj.View_Object->trackeditem2 = NULL;
				}
			}
		}
	}
}

void formationitem::AutoBloke ()
{
	if (movecode == GROUND_BLOKE)
	{
		if ((timeofday & 0x04)==0)
			World.Y = Trans_Obj.GetGroundLevel(this);

		if (leader && leader->waypoint==waypoint)
		{
	 		vel_x=leader->vel_x;
			vel_y=0;
	 		vel_z=leader->vel_z;
	 		vel_=leader->vel_;
			pitch=leader->pitch;
			roll=leader->roll;
			NewPosition ();

			if (vel_)
			{
				hdg=leader->hdg;
				HdgIntercept = leader->HdgIntercept;

				Anim_Control.SetPlayerAnim(this,ANIMATION_WALK);
			}
			else
				BlokeTalk();
		}
		else
		{

			if (	roll != ANGLES_0Deg
				||	!TimeLeft()	
				)
			{
				Anim_Control.SetPlayerAnim(this,ANIMATION_WALK);

				Coords3D p=*FindDesPos ();
					p.Y=World.Y;
				InterceptandRange (&p);

				roll=ANGLES_0Deg;

				SLong	reqvel;
				if (waypoint && waypoint->_vel)
		 			reqvel =  waypoint->_vel;
				else
					reqvel =  classtype->cruisevel;

				UWord	absangle = AbsAngle(hdg-HdgIntercept);
				if (absangle>ANGLES_30Deg)
				{
					reqvel*=float(ANGLES_180Deg-absangle)/ANGLES_180Deg;
				}
				Bool	level=CalcVelSub (reqvel);
						level&=CalcHdgRollFlat ();
				pitch=ANGLES_0Deg;

				CalcXYZVel ();

				if (vel_==0)	vel_=1;

				SLong	rangetime=(Range*10000)/vel_;
				if (	Range<desposrange
					||	rangetime<=Timer_Code.FRAMETIME*4
					)
				{
					ExecuteWayPointAction ();
				}
				else
				{
				}

				if (Math_Lib.rnd()<256)
					manoeuvretime = 500 + Math_Lib.rnd(500);

				vel_y=0;
				NewPosition ();
			}
			else
			{
				if (vel_)
				{
					if (follower)
						BlokeTalk();
					else
						BlokeDawdle();
				}
			}
		}
	}
	else
		Trans_Obj.MoveBlokeWithBrain(this,manoeuvretime);
}

void formationitem::AutoEmergencyVehicle ()
{
	if (leader && leader->waypoint==waypoint)
	{
	 	vel_x=leader->vel_x;
	 	vel_y=leader->vel_y;
	 	vel_z=leader->vel_z;
	 	vel_=leader->vel_;
		hdg=leader->hdg;
		pitch=leader->pitch;
		roll=leader->roll;
		vel_y=contourlist->GetVVel(this);
		NewPosition ();
	}
	else
	{
		if (	roll != ANGLES_0Deg
			||	!TimeLeft()	
			)
		{
			Coords3D p=*FindDesPos ();
			p.Y=World.Y;

			InterceptandRange (&p);

			roll=ANGLES_0Deg;

			SLong	reqvel;
			if (waypoint && waypoint->_vel)
		 		reqvel =  waypoint->_vel;
			else
				reqvel =  classtype->cruisevel;

			UWord	absangle = AbsAngle(hdg-HdgIntercept);
			if (absangle>ANGLES_30Deg)
			{
				reqvel*=ANGLES_180Deg-absangle;
				reqvel/=ANGLES_180Deg;
			}
			Bool	level=CalcVelSub (reqvel);
			
			level&=CalcHdgRollFlat ();

			pitch=ANGLES_0Deg;

			CalcXYZVel ();

			if (vel_==0)	vel_=1;

			SLong	rangetime=(Range*10000)/vel_;
			if (	Range<desposrange
				||	rangetime<=Timer_Code.FRAMETIME*4
				)
			{
				ExecuteWayPointAction ();
			}
			else
			{
				rangetime -=600;
				if (rangetime>30*100)
					rangetime=30*100;
				if (	level
					&&	rangetime>0)
					SetManoeuvreTime(rangetime);
			}
		}
		vel_y=contourlist->GetVVel(this);
		NewPosition ();
	}
}

void formationitem::AutoSlowTaxi ()
{
	if (leader && leader->waypoint==waypoint)
	{
	 	vel_x=leader->vel_x;
	 	vel_y=leader->vel_y;
	 	vel_z=leader->vel_z;
	 	vel_=leader->vel_;
		hdg=leader->hdg;
		pitch=leader->pitch;
		roll=leader->roll;
		vel_y=contourlist->GetVVel(this);
		NewPosition ();
	}
	else
	{
		if (	roll != ANGLES_0Deg
			||	!TimeLeft()	
			)
		{
			pitch=ANGLES_0Deg;
			
			vel_ -= Timer_Code.FRAMETIME*500;

			CalcXYZVel ();

			if (vel_<=0)
			{
				vel_= vel_x = vel_y = vel_z = 0;
				movecode = AUTO_NOPPILOT;
			}
		}
		vel_y=contourlist->GetVVel(this);
		NewPosition ();
	}
}

void	mobileitem::BlokeDawdle()
{
	vel_ = vel_x = vel_y = vel_z = 0;

	if (Anim_Control.Finished(this,ANIMATION_BORED) || Anim_Control.NeverStarted(this,ANIMATION_BORED))
		Anim_Control.SetPlayerAnim(this,ANIMATION_BORED);
}

void	mobileitem::BlokeTalk()
{
	formationitem*	formthis = (formationitem*)this;

	vel_ = vel_x = vel_y = vel_z = 0;

	if (Anim_Control.Finished(this,ANIMATION_TALK) || Anim_Control.NeverStarted(this,ANIMATION_TALK))
	{
		SLong	tmpx = 0;
		SLong	tmpz = 0;

		formationitem*	tmpitem = formthis->leader;
		if (!tmpitem)
			tmpitem = formthis->follower;

		tmpx = tmpitem->World.X - World.X;
		tmpz = tmpitem->World.Z - World.Z;

		formthis->HdgIntercept = Math_Lib.arctan(tmpx,tmpz);

		Anim_Control.SetPlayerAnim(this,ANIMATION_TALK);
	}

	SWord	hdgDelta = SWord(HdgIntercept);
	hdgDelta -= SWord(hdg);

	hdg += Angles(hdgDelta>>1);
}

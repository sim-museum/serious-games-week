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

#define IN_SAGMOVE
#include "DOSDEFS.H"
#include "MYERROR.H"
#include "WORLDINC.H"
#include "AIRSTRUC.H"
#include "BFNUMBER.H"
#include "PERSONS2.H"
#include "CSTRING.H"
#include "PACKAGE.H"
#include	"SAVEGAME.H"
#include "MISSMAN2.H"
#include "MYTIME.H"
#define	 sagmove_REQUIRED	SAGAirstruc:AirStruc
#include "SAGMOVE.H"
#define	 sagmove_REQUIRED	SAGairgrp:info_airgrp
#define PARAMS	int p, int s
#include "SAGMOVE.H"  
#include "MYMATH.H"	  
#include "ANIMDATA.H"
#include "SHPINSTR.H"
#include "SAVEGAME.H"
#include "GROUPITT.H"
#if defined(BOB_LINUX)
#include "bob_airfield_ground.h"
extern "C" int bob_coarse_ground_cm(long x_cm, long z_cm);
#endif
#include "3DCOM.H"
#include "3DCODE.H"
#include "PLANETYP.H"
#include "AIRSTRUC.H"
#include "AI.H"
#include "AAA.H"
#include	"SQDDIARY.H"
#include "NODEBOB.H"
#include "RCHATTER.H"
#include "REPLAY.H"
#include	"IMPACT.H"
#include "SHAPES.H"
#include "VIEWSEL.H"
#include "MODEL.H"
#include "MONOTXT.H"
#include	"MILES.H"

#if BOB_LINUX
#include <cstdio>
#include <cstdlib>
static int bobTraceSag() { static int t=-1; if(t<0) t=getenv("BOB_TRACE_SAG")?1:0; return t; }
#endif

#define MIN_NUM_ACS 240
#define MAX_NUM_ACS 256

extern RequiredBankDataElement 	CombatReqBankData[];
bool	ItemBase::OverFrance(Coords3D& w)
{
	return (w.X-w.Z>METRES100KM);

}
void	SAGAirstruc::MoveAllSAGs(WorldStuff& world)
{

	for (int i=SagBAND;i!=SagBANDEND;i++)
	{
		SAGAirstruc* as=Persons2::ConvertPtrUID(UniqueID(i));
		if (as)
		{
#if BOB_LINUX
			if (getenv("BOB_TRACE_SAG_LOOP"))
				fprintf(stderr,"[sag] i=%d as=%p mc=%d deaded=%d deadtime=%d size=%d uid=%d\n",
					i,(void*)as,(int)as->movecode,(int)as->Status.deaded,
					(int)as->Status.deadtime,(int)as->Status.size,(int)as->uniqueID.count);
#endif
			UWord	oldsector=0xFFFF;
			if(as->movecode != AUTOSAG_WAITTAKEOFF)
				oldsector=	world.GetSector(as);

			as->MoveSAG();

			if(oldsector!=0xFFFF)
			{
				UWord	newsector=	world.GetSector(as);
#ifdef NDEBUG
				if (newsector!=oldsector)
#endif
				{
					world.RemoveFromSector(as,oldsector);
					world.AddToWorld(as);
				}
				as->uniqueID.changed = FALSE;
			}
			else
				oldsector = oldsector;
		}
	}

	if ((timeofday & 511) == 0)
		for (int i=SagBAND;i!=SagBANDEND;i++)
		{
			SAGAirstruc* as=Persons2::ConvertPtrUID(UniqueID(i));
			if (as)
				as->DecideSAG();
		}

}

void	SAGAirstruc::MoveSAG()
{
	assert(((movecode &-2)!=AUTOSAG_TRACKEXPFOLLOW) == (fly.expandedsag==NULL));
	assert((movecode == AUTOSAG_DESTROYED) || (movecode == AUTOSAG_DEATHGLIDE) || (!Status.deadtime));

	AutoMoveCodeTypeSelect lastmovecode=movecode;
	switch (movecode)
	{
	case	AUTOSAG_WAITTAKEOFF:	SAGMovementWaitTakeOff();		break;	
	case	AUTOSAG_TAKEOFF:		SAGMovementTakeOff();			break;
	case	AUTOSAG_FOLLOWWP:		SAGMovementFollowWP();			break;
	case	AUTOSAG_FOLLOWWPHOME:	SAGMovementFollowWP();			break;
	case	AUTOSAG_LANDING:		SAGMovementLanding();			break;
	case	AUTOSAG_REFUELLING:		SAGMovementLanded();			break;
	case	AUTOSAG_PRECOMBAT:		SAGMovementPreCombat();			break;
	case	AUTOSAG_COMBAT:			SAGMovementCombat();			break;
	case	AUTOSAG_COMBATCIRCLES:	SAGMovementCombatCircles();		break;
	case	AUTOSAG_POSTCOMBAT:		SAGMovementPostCombat();		break;
	case	AUTOSAG_BOMBAPPROACH:	SAGMovementBombingApproach();	break;
	case	AUTOSAG_BOMB:			SAGMovementBombing();			break;
	case	AUTOSAG_DEATHGLIDE:		SAGMovementDeathGlide();		break;
	case	AUTOSAG_TRACKEXPFOLLOW:	SAGMovementTrackExpanded();		break;
	case	AUTOSAG_TRACKEXPCOMBAT:	SAGMovementTrackExpandedCombat();break;
	case	AUTOSAG_DESTROYED:		SAGMovementDestroyed();			break;
	case	AUTOSAG_LAST:			SAGMovementLanded();			break;
	}

#ifndef _NDEBUG
	switch (movecode)
	{
		case	AUTOSAG_TAKEOFF:
		case	AUTOSAG_FOLLOWWP:
		case	AUTOSAG_FOLLOWWPHOME:
		case	AUTOSAG_LANDING:
		case	AUTOSAG_PRECOMBAT:
		case	AUTOSAG_COMBAT:
		case	AUTOSAG_COMBATCIRCLES:
		case	AUTOSAG_POSTCOMBAT:
		case	AUTOSAG_BOMBAPPROACH:
		case	AUTOSAG_BOMB:
			break;
		case	AUTOSAG_TRACKEXPFOLLOW:
		case	AUTOSAG_TRACKEXPCOMBAT:
			assert(fly.expandedsag);
			if(uniqueID.changed == FALSE)
				int DoNothingForABreakpoint = 0;
	}
#endif

	assert(((movecode &-2)!=AUTOSAG_TRACKEXPFOLLOW) == (fly.expandedsag==NULL));
	assert((movecode == AUTOSAG_DESTROYED) || (movecode == AUTOSAG_DEATHGLIDE) || (!Status.deadtime));

	weap.ShootDelay = weap.ShootDelay - Timer_Code.FRAMETIME;
	if(weap.ShootDelay < 0)
		weap.ShootDelay = 0;
}


void	SAGAirstruc::DecideSAG()
{
	assert(((movecode &-2)!=AUTOSAG_TRACKEXPFOLLOW) == (fly.expandedsag==NULL));
	AutoMoveCodeTypeSelect lastmovecode=movecode;

	if(		(movecode != AUTOSAG_TRACKEXPFOLLOW) 
		&&	(movecode != AUTOSAG_TRACKEXPCOMBAT) 
		&&	(movecode != AUTOSAG_DESTROYED)		)
	{
		GroupItterator gi(shape,Anim);
		gi++;
		int totalac = fly.numinsag;
		int elementson = 0;
		while (totalac--)
		{
			if(!gi.AnimDataMAD().IsInvisible)
				elementson++;
			gi++;
		}

		if(!elementson)
		{
			DestroySag();
		}
	}

	switch (movecode)
	{
	case	AUTOSAG_WAITTAKEOFF:	SAGDecisionWaitTakeOff();			break;	
	case	AUTOSAG_TAKEOFF:		SAGDecisionTakeOff();				break;
	case	AUTOSAG_FOLLOWWP:		SAGDecisionFollowWP();				break;
	case	AUTOSAG_FOLLOWWPHOME:	SAGDecisionFollowWP();				break;
	case	AUTOSAG_LANDING:		SAGDecisionLanding();				break;
	case	AUTOSAG_REFUELLING:		SAGDecisionLanded();				break;
	case	AUTOSAG_PRECOMBAT:		SAGDecisionPreCombat();				break;
	case	AUTOSAG_COMBAT:			SAGDecisionCombat();				break;
	case	AUTOSAG_COMBATCIRCLES:	SAGDecisionCombatCircles();			break;
	case	AUTOSAG_POSTCOMBAT:		SAGDecisionPostCombat();			break;
	case	AUTOSAG_BOMBAPPROACH:	SAGDecisionBombingApproach();		break;
	case	AUTOSAG_BOMB:			SAGDecisionBombing();				break;
	case	AUTOSAG_TRACKEXPFOLLOW:	SAGDecisionTrackExpanded();			break;
	case	AUTOSAG_TRACKEXPCOMBAT:	SAGDecisionTrackExpandedCombat();	break;
	case	AUTOSAG_DESTROYED:		SAGDecisionDestroyed();				break;
	case	AUTOSAG_LAST:			SAGDecisionLanded();				break;
	}
	assert(((movecode &-2)!=AUTOSAG_TRACKEXPFOLLOW) == (fly.expandedsag==NULL));
	lastmovecode=movecode;
	
	if(		(movecode != AUTOSAG_REFUELLING)
		&&	(movecode != AUTOSAG_DESTROYED)	
		&&	(movecode != AUTOSAG_DEATHGLIDE)	
		&&	(movecode != AUTOSAG_LAST)	)
		if((movecode == AUTOSAG_COMBAT) || (ai.attacker))
			TryToExpandSag(true);
		else 
			TryToExpandSag(false);

	assert(((movecode &-2)!=AUTOSAG_TRACKEXPFOLLOW) == (fly.expandedsag==NULL));
}
inline PlaneTypeSelect MergeTypes(PlaneTypeSelect pts)
{
	if (pts>PT_GER_NONFLY)
		pts=PT_GER_NONFLY;
	return pts;
}

void AirStruc::TryToExpandSag(bool forced)
{
	if(fly.expandedsag)
		return;
	PlaneTypeSelect actype = MergeTypes(classtype->planetext);
	if(classtype->planetext > PT_GER_NONFLY)
		actype = PT_GER_NONFLY;
	FP Range2 = Distance3DSquared(&Persons2::PlayerGhostAC->World);
	if(Range2 < FP(2 * VISIBLERANGE) * FP(2 * VISIBLERANGE))
	{
		FP TriggerRange2 = Persons3::sagexpcounts[actype].currenttriggerrange;
		TriggerRange2 *= TriggerRange2;

		if(forced)
			Range2 *= (1.0 / (4.0 * 4.0));
		if(Range2 < TriggerRange2)
		{
			if(Persons3::sagexpcounts[actype].numavailable - Persons3::sagexpcounts[actype].numactive >= fly.numinsag)
			{
				if(Persons3::SagExpansionCounter::totalexpanded >= MAX_NUM_ACS)
					for(int i = PT_BRIT_FLYABLE; i <= PT_GER_NONFLY; i++)
					{
						Persons3::sagexpcounts[i].currenttriggerrange *= 0.95;
						if(Persons3::sagexpcounts[i].currenttriggerrange < Persons3::sagexpcounts[i].mintriggerrange)
							Persons3::sagexpcounts[i].currenttriggerrange = Persons3::sagexpcounts[i].mintriggerrange;
					}
				else
					ExpandSag(false);
			}
			else
				Persons3::sagexpcounts[actype].currenttriggerrange = FSqrt(Range2);
		}
		else
			if(Persons3::SagExpansionCounter::totalexpanded < MIN_NUM_ACS)
				if(Persons3::sagexpcounts[actype].numavailable - Persons3::sagexpcounts[actype].numactive >= fly.numinsag)
					Persons3::sagexpcounts[actype].currenttriggerrange *= 1.10;

		if(Persons3::sagexpcounts[actype].currenttriggerrange < Persons3::sagexpcounts[actype].mintriggerrange)
			Persons3::sagexpcounts[actype].currenttriggerrange = Persons3::sagexpcounts[actype].mintriggerrange;
		if(Persons3::sagexpcounts[actype].currenttriggerrange > Persons3::sagexpcounts[actype].maxtriggerrange)
			Persons3::sagexpcounts[actype].currenttriggerrange = Persons3::sagexpcounts[actype].maxtriggerrange;
		assert((movecode&-2)!=AUTOSAG_TRACKEXPFOLLOW || fly.expandedsag);
	}
}

void AirStruc::PreExpandSags(int baseSAGshape)
{
	for(int actype = AEROBATIC_HIGH; actype >= AEROBATIC_LOW; actype--)
	{
		if(baseSAGshape >= SAGB7)
			break;

		bool breakout = false;

		for(int i = 0; (i < ArtInt::ACARRAYSIZE) && (!breakout); i++)
			if((ArtInt::ACArray[i]) && (ArtInt::ACArray[i]->classtype->aerobaticfactor == actype))
			{
				AirStrucPtr ac = ArtInt::ACArray[i];
				for(int j = i + 1; j < ArtInt::ACARRAYSIZE; j++)
				{
					if((ArtInt::ACArray[j]) && (ArtInt::ACArray[j]->shape == ac->shape))
					{
						SHAPE.CopyGroup(ac->shape, ShapeNum(baseSAGshape));

						ac->shape = ShapeNum(baseSAGshape);
						baseSAGshape = ShapeNum(baseSAGshape + 1);
						if(baseSAGshape >= SAGB7)
							breakout = true;
						break;
					}
				}
			}
	}



	AirStrucPtr	array[ArtInt::ACARRAYSIZE] = {0};
	float		dist2[ArtInt::ACARRAYSIZE] = {0};

	for(int i = 0; i < ArtInt::ACARRAYSIZE; i++)
		if(		(ArtInt::ACArray[i]) && (!ArtInt::ACArray[i]->fly.expandedsag)
			&&	(ArtInt::ACArray[i]->movecode != AUTOSAG_LAST)	)
		{
			array[i] = ArtInt::ACArray[i];
			if(array[i])
			{
				dist2[i] = Persons2::PlayerGhostAC->Distance3DSquared(&array[i]->World);
				if(array[i]->classtype->aerobaticfactor == AEROBATIC_LOW)
					dist2[i] *= 4;
				if((array[i]->movecode == AUTO_COMBAT) || (array[i]->ai.attacker))
					dist2[i] /= 16;
			}
			else
				dist2[i] = -1;
			if(dist2[i] > FP(VISIBLERANGE) * FP(VISIBLERANGE))
			{
				array[i] = NULL;
				dist2[i] = -1;
			}
		}
		else
		{
			array[i] = NULL;
			dist2[i] = -1;
		}

	while(Persons3::SagExpansionCounter::totalexpanded < 3 * MAX_NUM_ACS / 4)
	{
		for(int ac = PT_BRIT_FLYABLE; ac <= PT_GER_NONFLY; ac++)
			if(Persons3::sagexpcounts[ac].numavailable - Persons3::sagexpcounts[ac].numactive < 16)
				for(int i = 0; i < ArtInt::ACARRAYSIZE; i++)
					if(array[i])
					{
						PlaneTypeSelect actype = MergeTypes(array[i]->classtype->planetext);
						if(array[i]->classtype->planetext > PT_GER_NONFLY)
							actype = PT_GER_NONFLY;
						if(actype == ac)
						{
							array[i] = NULL;
							dist2[i] = -1;
						}
					}

		int closesti = -1;
		for(int i = 0; i < ArtInt::ACARRAYSIZE; i++)
			if(array[i])
			{
				if((closesti == -1) || (dist2[i] < dist2[closesti]))
					closesti = i;
			}
		if(closesti == -1)
			break;
		else
		{
			array[closesti]->ExpandSag();
			if(array[closesti]->fly.expandedsag->movecode == AUTO_COMBAT)
				for(AirStrucPtr ld = array[closesti]->fly.expandedsag; ld; ld = ld->fly.nextflight)
					for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
					{
						const int COMBATRADIUS = 50000;

						mobileitem::currworld->RemoveFromWorld(ac);

						ac->World.X += Math_Lib.rnd(2 * COMBATRADIUS) - COMBATRADIUS;
						ac->World.Y += Math_Lib.rnd(COMBATRADIUS) - COMBATRADIUS / 2;
						ac->World.Z += Math_Lib.rnd(2 * COMBATRADIUS) - COMBATRADIUS;
						ac->pitch = Angles(ANGLES_315Deg + Math_Lib.rnd(ANGLES_90Deg));
						ac->hdg   = Angles(Math_Lib.rnd(ANGLES_359Deg));
						ac->roll  = Angles(Math_Lib.rnd(ANGLES_359Deg));
						if(ac->ai.unfriendly)
						{
							ac->InterceptandRange(AirStrucPtr(ac->ai.unfriendly));
							ac->pitch = ac->PitchIntercept;
							ac->hdg   = ac->HdgIntercept;
						}

						mobileitem::currworld->AddToWorld(ac);
					}

			PlaneTypeSelect actype = MergeTypes(array[closesti]->classtype->planetext);
			if(array[closesti]->classtype->planetext > PT_GER_NONFLY)
				actype = PT_GER_NONFLY;
			Persons3::sagexpcounts[actype].currenttriggerrange = FSqrt(dist2[closesti]);
			array[closesti] = NULL;
			dist2[closesti] = -1;
		}
	}
}


void	SAGAirstruc::SAGWPAction()
{
	ai.LastAction()=waypoint->action;

	if(		(classtype->visible == ME109) && (waypoint->wpname == WP_fighterlimit)
		&&	(fly.leadflight) && (fly.leadflight->classtype->aerobaticfactor != AEROBATIC_HIGH)		)
		fly.leadflight = NULL;

	if (waypoint->range<METRES5000)
		waypoint=waypoint->NextWP(this);
	information = IF_OUT_POS;
	manoeuvretime = 0;
}

void	Profile::MoveSAGs()
{
	Math_Lib.ResetRndCount();
#if defined(BOB_LINUX)
	{	extern void* bdg_rnd6_ra[64]; extern int bdg_rnd6_n[64]; extern int bdg_rnd6_on;
		if (bdg_rnd6_on>0)
		{	static char* base=(char*)&Profile::MoveSAGs; fprintf(stderr,"[rnd6] t=%ld base=%p",(long)MMC.currtime,(void*)base);
			for (int i=0;i<64 && bdg_rnd6_ra[i];i++) { fprintf(stderr," %p:%d",bdg_rnd6_ra[i],bdg_rnd6_n[i]); bdg_rnd6_ra[i]=0; bdg_rnd6_n[i]=0; }
			fprintf(stderr,"\n"); } }
	if (getenv("BOB_TRACE_SAGCYC"))
	{
		fprintf(stderr,"[sagcyc] t=%ld bc=%d,%d,%d\n",(long)MMC.currtime,(int)Math_Lib.Getbval(),(int)Math_Lib.Getcval(),(int)Math_Lib.GetRndCount());
		for (int p=0;p<Profile::MAX_PACKS;p++)
			for (int s=0,ms=Todays_Packages[p].squadlist;s<ms;s++)
				if (Todays_Packages[p][s].instance)
					fprintf(stderr,"[sagcyc]  p=%d s=%d st=%d tko=%ld fuel=%ld nac=%d\n",p,s,(int)Todays_Packages[p][s].status,(long)Todays_Packages[p][s].takeofftime,(long)Todays_Packages[p][s].fuelleft,(int)Todays_Packages[p][s].numacleft);
	}
#endif
	SAGairgrp::MoveAllSAGs();
	info_grndgrp::MoveConvoySAGs();
}
void	info_grndgrp::MoveConvoySAGs()
{
	ItemBasePtr p;
	for (int u=BritBoatBAND;u<PowerStationBAND;u++)
		if ((p=Persons2::ConvertPtrUID(UniqueID(u)))!=NULL)
			if (p->Status.size==MOBILESIZE)
			{
				info_grndgrp* g=*p;
				switch (g->movecode.Evaluate())
				{
				case GOT_UNDEFINED_VAL:
				case GROUND_TAXI:
					TargetConvoy* c=Node_Data[UniqueID(u)];
					g->AutoFollowWP(c);
					c->X=g->World.X;
					c->Z=g->World.Z;
				}
			}
}

int		NodeData::GroundVisible(item* trg,int* failedspotter)	
{return GroundVisible(trg->World,failedspotter); }
int		NodeData::GroundVisible(Coords3D& trg,int* failedspotter)
{
	int rv=Art_Int.GroundVisible(trg,failedspotter);
	if (rv)
	{
		TargetGroupPtr tg=operator[](UniqueID(rv));
		if (tg)
		{
			if (tg->truestatus>=Target::TS_NEARLYDESTROYED)
			{
				rv=UID_NULL;

			}
		}

	}
	if (!rv)
		if (*failedspotter && *failedspotter!=IllegalBAND)
		{
			UniqueID primary=UniqueID(*failedspotter);
			for (int slot=0;slot<2;slot++)
			{
				UniqueID probreturn=Art_Int.GetSecondarySpotter(trg,primary,slot);
				if (probreturn)
				{
					TargetGroupPtr tg=operator[](UniqueID(probreturn));
					if (tg->truestatus<Target::TS_NEARLYDESTROYED)
						return probreturn;
				}
			}
		}
	return rv;
}
struct	GroundDetection
{	virtual	bool	SetDetectionLevel(int p,int s,int r,SAGairgrp* as)=0;	};
struct RAFDetectRAF:GroundDetection
{	bool	SetDetectionLevel(int p,int s,int re,SAGairgrp* as)
	{
		bool	rv=false;
		if (Todays_Packages[p][s].numacleft)
		{
			Todays_Packages[p][s].squaddetected=true;
			Todays_Packages[p][s].playercansee=true;
			Todays_Packages[p].raidnumentries[re].detector=Profile::ACCONTACTBASE;
			if (as->target.Evaluate()!=ENABLE_COMPLEX_VAL && as->target.Evaluate()!=0)
			{
				int tp,ts,tr;
				if (Todays_Packages.GetACSquadEntry(UniqueID(as->target.Evaluate()),tp,ts))
				{
					rv=true;
					tr=Todays_Packages[tp].GetRaidIndFromSquadEntry(ts);
					Todays_Packages[tp][ts].squaddetected=true;
					Todays_Packages[tp][ts].playercansee=true;
					Todays_Packages[tp].raidnumentries[tr].detector=Profile::ACCONTACTBASE;
				}
			}

		}
		else
		{
			Todays_Packages[p][s].squaddetected=false;
			Todays_Packages[p][s].playercansee=false;
		}
		return rv;
}	};
struct LWDetectRAF:GroundDetection
{	bool	SetDetectionLevel(int p,int s,int re,SAGairgrp* as)
	{
		bool	rv=false;
		if (Todays_Packages[p][s].numacleft && as->target.Evaluate()!=ENABLE_COMPLEX_VAL && as->target.Evaluate()!=0)
		{
			Todays_Packages[p][s].squaddetected=true;
			Todays_Packages[p][s].playercansee=true;
			if (Todays_Packages[p].raidnumentries[re].raidnum==0)
			   	Todays_Packages[p].raidnumentries[re].raidnum=++Todays_Packages.nextsortienum;
			Todays_Packages[p].raidnumentries[re].detector=Profile::ACCONTACTBASE;
			rv=true;

		}
		else
		{
			if (Todays_Packages[p].raidnumentries[re].detector==Profile::NOWLOST)
				Todays_Packages[p][s].squaddetected=false;
		}
		return rv;
}	};
struct LWDetectLW:GroundDetection
{	bool	SetDetectionLevel(int p,int s,int re,SAGairgrp* as)
	{
		if (Todays_Packages[p][s].numacleft==0)
		{
			Todays_Packages[p][s].playercansee=false;
			Todays_Packages[p][s].squaddetected=false;
			return false;
		}

		bool	rv=false;
		Todays_Packages[p].raidnumentries[re].detector=Profile::ACCONTACTBASE;
		int unseen;
		int seen = Node_Data.GroundVisible(as,&unseen);
#if defined(BOB_LINUX)
		{ static int td=-1; if (td<0) td=getenv("BOB_TRACE_DET")?1:0; if (td) fprintf(stderr,"[det] t=%d p=%d s=%d re=%d seen=%d unseen=%d n=%d det=%d y=%d X=%d Z=%d rn=%u\n",(int)MMC.currtime,p,s,re,seen,unseen,(int)Todays_Packages[p][s].numacleft,(int)Todays_Packages[p].raidnumentries[re].detector,(int)Todays_Packages[p].raidnumentries[re].prevpositions[0].Y,(int)as->World.X,(int)as->World.Z,(unsigned)Math_Lib.GetRndCount()); }
#endif

		if (seen==UID_NULL)
		{
				if (unseen!=UID_NULL)
				{
					TargetRadarPtr tr=Node_Data[UniqueID(unseen)];
					if (tr&& (tr->mobileunit || tr->patroller))
					{
						ItemBasePtr ir=Persons2::ConvertPtrUID(UniqueID(unseen));
						Float maxdist=METRES15KM*METRES15KM;
						if (tr->mobileunit)
							maxdist=METRES80KM*METRES80KM;
						if (Math_Lib.DistanceSquared(ir->World.X-as->World.X,ir->World.Z-as->World.Z)<maxdist)
							seen=unseen;
					}

				}
		}
		if (unseen)
			rv=true;
		
#if BOB_LINUX
		if (getenv("BOB_TRACE_DETECT")) {
			static long runs=0, sawIt=0, hadUnseen=0, firstDet=0, calledSRI=0;
			runs++;
			if (seen != UID_NULL) sawIt++;
			if (unseen) hadUnseen++;
			if (seen != UID_NULL && Todays_Packages[p].raidnumentries[re].prevpositions[0].Y==-1) {
				firstDet++;
				if (!Todays_Packages[p].raidnumentries[re].raidintercepted) calledSRI++;
			}
			if (runs % 100 == 0 || runs == 1)
				fprintf(stderr,"[lwdetectlw] runs=%ld groundradar-saw=%ld unseen-spotter=%ld "
				               "first-detection=%ld would-call-SetRAFIntercept=%ld\n",
				        runs,sawIt,hadUnseen,firstDet,calledSRI), fflush(stderr);
		}
#endif
		Todays_Packages[p][s].playercansee=true;
		Todays_Packages[p][s].squaddetected=true;
		if (as->target.Evaluate()!=ENABLE_COMPLEX_VAL && as->target.Evaluate()!=0)
		{
			int tp,ts,tr;
			if (Todays_Packages.GetACSquadEntry(UniqueID(as->target.Evaluate()),tp,ts))
			{
				tr=Todays_Packages[tp].GetRaidIndFromSquadEntry(ts);
				Todays_Packages[tp][ts].playercansee=true;
				Todays_Packages[tp][ts].squaddetected=true;
				Todays_Packages[tp].raidnumentries[tr].detector=Profile::ACCONTACTBASE;
			}
		}
		if (seen!=UID_NULL)
		{
			TargetRadarPtr tr=Node_Data[UniqueID(unseen)];
			if (tr!=NULL && tr->patroller)
			{
				ItemBasePtr ir=Persons2::ConvertPtrUID(UniqueID(unseen));
				if (Math_Lib.DistanceSquared(ir->World.X-as->World.X,ir->World.Z-as->World.Z)<METRES50KM*METRES50KM)
					SAGairgrp::SendFighterPatrols(UniqueID(unseen),Todays_Packages[p][s].instance,p,s);
			}
			if (Todays_Packages[p].raidnumentries[re].prevpositions[0].Y==-1)
			{
				if (Todays_Packages[p].raidnumentries[re].raidnum==0)
					Todays_Packages[p].raidnumentries[re].raidnum=++Todays_Packages.nextraidnum;
				Todays_Packages[p].raidnumentries[re].prevpositions[0].Y=0;
				Todays_Packages[p].raidnumentries[re].prevpositions[1].Y=0;
				Todays_Packages[p].raidnumentries[re].prevpositions[2].Y=0;

				if (re && Todays_Packages[p].raidnumentries[0].raidnum)
				{		
				
				}
				else
				{
					info_waypointPtr wp=Persons2::ConvertPtrUID(as->wpref);
					if (	(Todays_Packages[p][s].method<Profile::AM_ESCORTTYPES && wp->uid!=-SGR_WPP_BombRendezvous)
						||	(Todays_Packages[p][s].method>=Profile::AM_ESCORTTYPES && wp->uid!=-SGR_WPP_EscRendezvous)	
						)
						if (!Todays_Packages[p].raidnumentries[re].raidintercepted)
							RAFDirectivesResults::SetRAFIntercept(p,re,false);

				}
			}
		}
		return rv;
}	};
struct RAFDetectLW:GroundDetection
{	bool	SetDetectionLevel(int p,int s,int re,SAGairgrp* as)
	{  
		if (Todays_Packages[p][s].numacleft==0)
		{
			Todays_Packages[p][s].playercansee=false;
			Todays_Packages[p][s].squaddetected=false;
			return false;
		}
		bool rv=false;
		int unseen;
		int seen = Node_Data.GroundVisible(as,&unseen);
#if defined(BOB_LINUX)
		{ static int td=-1; if (td<0) td=getenv("BOB_TRACE_DET")?1:0; if (td) fprintf(stderr,"[det] t=%d p=%d s=%d re=%d seen=%d unseen=%d n=%d det=%d y=%d X=%d Z=%d rn=%u\n",(int)MMC.currtime,p,s,re,seen,unseen,(int)Todays_Packages[p][s].numacleft,(int)Todays_Packages[p].raidnumentries[re].detector,(int)Todays_Packages[p].raidnumentries[re].prevpositions[0].Y,(int)as->World.X,(int)as->World.Z,(unsigned)Math_Lib.GetRndCount()); }
#endif
		if (seen==UID_NULL)
		{
				if (unseen!=UID_NULL)
				{
					TargetRadarPtr tr=Node_Data[UniqueID(unseen)];
					if (tr&& (tr->mobileunit || tr->patroller))
					{
						ItemBasePtr ir=Persons2::ConvertPtrUID(UniqueID(unseen));
						Float maxdist=METRES15KM*METRES15KM;
						if (tr->mobileunit)
							maxdist=METRES80KM*METRES80KM;
						if (Math_Lib.DistanceSquared(ir->World.X-as->World.X,ir->World.Z-as->World.Z)<maxdist)
							seen=unseen;
					}

				}
		}
		if (unseen)
			rv=true;
		if (seen)
		{
			Todays_Packages[p][s].playercansee=true;
			Todays_Packages[p][s].squaddetected=true;
			TargetRadarPtr tr=Node_Data[UniqueID(unseen)];
			if (tr!=NULL && tr->patroller)
			{
				ItemBasePtr ir=Persons2::ConvertPtrUID(UniqueID(unseen));
				if (Math_Lib.DistanceSquared(ir->World.X-as->World.X,ir->World.Z-as->World.Z)<METRES50KM*METRES50KM)
					SAGairgrp::SendFighterPatrols(UniqueID(unseen),Todays_Packages[p][s].instance,p,s);
			}
			rv=true;
			if (seen==IllegalBAND)
				Todays_Packages[p].raidnumentries[re].detector=Profile::EYE;
			else
			if (seen>CHRadarBAND)
				Todays_Packages[p].raidnumentries[re].detector=seen-CHRadarBAND+Profile::CHBASE;
			else
				Todays_Packages[p].raidnumentries[re].detector=seen-CLRadarBAND+Profile::CHBASE;
		}
		else
		{
			Todays_Packages[p][s].squaddetected=false;
		}
		if (as->target.Evaluate()!=ENABLE_COMPLEX_VAL && as->target.Evaluate()!=0)
		{
			Todays_Packages[p][s].playercansee=true;
			Todays_Packages[p][s].squaddetected=true;
			Todays_Packages[p].raidnumentries[re].detector=Profile::ACCONTACTBASE;
		}

		if (Todays_Packages[p].raidnumentries[re].detector!=Profile::UNDETECTED)
			if (Todays_Packages[p].raidnumentries[re].prevpositions[0].Y==-1	)
			{
				if (Todays_Packages[p].raidnumentries[re].raidnum==0)
					Todays_Packages[p].raidnumentries[re].raidnum=++Todays_Packages.nextraidnum;

				if (	re && Todays_Packages[p].raidnumentries[0].prevpositions[0].Y!=-1
					&&	!ItemBase::OverFrance(Todays_Packages[p].raidnumentries[0].prevpositions[0])
					)
				{
					Node_Data.intel.AddMessage(IntelMsg::HIGH_SPOTTING_LW_WOMAN,AS_RAID_FORMING,SCRIPT_RAIDSPLITS ,Todays_Packages[p][s].instance,Todays_Packages[p][s].instance,TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p].CountRaid(s)));
					Todays_Packages.SplitExistingResponsesTo(p,re);
				}
				else
				{
					info_waypointPtr wp=Persons2::ConvertPtrUID(as->wpref);
					if (	(Todays_Packages[p][s].method<Profile::AM_ESCORTTYPES && wp->uid!=-SGR_WPP_BombRendezvous)
						||	(Todays_Packages[p][s].method>=Profile::AM_ESCORTTYPES && wp->uid!=-SGR_WPP_EscRendezvous)	
						)
						if (!Todays_Packages[p].raidnumentries[re].raidintercepted)
							RAFDirectivesResults::SetRAFIntercept(p,re,false);
					if (Todays_Packages[p].squadlist>2)
						Node_Data.intel.AddMessage(IntelMsg::HIGH_SPOTTING_LW_WOMAN,AS_RAID_FORMING,SCRIPT_NEWRAID ,Todays_Packages[p][s].instance,Todays_Packages[p][s].instance,TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p].CountRaid(s)));
					else
						Node_Data.intel.AddMessage(IntelMsg::HIGH_SPOTTING_LW_WOMAN,AS_RAID_FORMING,SCRIPT_NEWRAID ,Todays_Packages[p][s].instance,Todays_Packages[p][s].instance,TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p].CountRaid(s)));
				}
				Todays_Packages[p].raidnumentries[re].prevpositions[0].Y=0;
				Todays_Packages[p].raidnumentries[re].prevpositions[1].Y=0;
				Todays_Packages[p].raidnumentries[re].prevpositions[2].Y=0;
			}

		return rv;

}	};

int	DEBUGACPACKNUM=0,DEBUGSQNUM=0;
int	DEBUGMOVECODE;
int	DEBUGCOLUMN=2;
int COMBATSHIFT=0;
void	SAGairgrp::MoveAllSAGs(WorldStuff&)
{
	Campaign::AccelType	reqacceltype=Campaign::ACCEL_NONRAIDSPD	;
	if (Campaign::AnyDialogsOpen())
		reqacceltype=Campaign::ACCEL_DIALOGSPEED;
#if BOB_LINUX
	if (getenv("BOB_TRACE_CLOCK")) {
		static int lastReq = -99; static long calls = 0;
		calls++;
		if ((int)reqacceltype != lastReq) {
			lastReq = (int)reqacceltype;
			fprintf(stderr, "[sagmove] call #%ld: reqacceltype=%d (AnyDialogsOpen=%d) curracceltype=%d\n",
				calls, (int)reqacceltype, (int)Campaign::AnyDialogsOpen(), (int)MMC.curracceltype);
		}
	}
#endif

	GroundDetection	*DetectLW,*DetectRAF;
	RAFDetectRAF	RAFDetectRAFinst;
	RAFDetectLW		RAFDetectLWinst;
	LWDetectRAF		LWDetectRAFinst;
	LWDetectLW		LWDetectLWinst;
	if (Todays_Packages.localplayer==NAT_RAF)
	{
		DetectLW=&RAFDetectLWinst;
		DetectRAF=&RAFDetectRAFinst;
	}
	else
	{
		DetectLW=&LWDetectLWinst;
		DetectRAF=&LWDetectRAFinst;
	}

#if BOB_LINUX
	if (getenv("BOB_TRACE_DETECT")) {
		static unsigned long lastFp = 0; static int dumps = 0; static long calls = 0;
		calls++;
		unsigned long fp = 0; int live = 0;
		for (int p=0;p<Profile::MAX_PACKS;p++) {
			int sq = 0;
			for (int s=0,ms=Todays_Packages[p].squadlist;s<ms;s++)
				if (Todays_Packages[p][s].instance) sq++;
			if (!sq) continue;
			live++;
			fp = fp*131 + (unsigned)p*7 + (unsigned)Todays_Packages[p].attackmethod*29
			   + (unsigned)Todays_Packages[p].packagestatus*3 + (unsigned)sq;
			for (int s2=0,ms2=Todays_Packages[p].squadlist;s2<ms2;s2++)
				if (Todays_Packages[p][s2].instance)
					fp = fp*17 + (unsigned)Todays_Packages[p][s2].status;
		}
		if (fp != lastFp && dumps < 40) {
			lastFp = fp; dumps++;
			fprintf(stderr,"[detect] CENSUS #%d at call %ld: localplayer=%d (NAT_RAF=%d) "
			               "AM_LWPACKS=%d AM_INTERCEPT=%d — %d live package(s)\n",
			        dumps,calls,(int)Todays_Packages.localplayer,(int)NAT_RAF,
			        (int)Profile::AM_LWPACKS,(int)Profile::AM_INTERCEPT,live);
			for (int p=0;p<Profile::MAX_PACKS;p++) {
				int sq = 0;
				for (int s=0,ms=Todays_Packages[p].squadlist;s<ms;s++)
					if (Todays_Packages[p][s].instance) sq++;
				if (!sq) continue;
				fprintf(stderr,"[detect]   pack=%-3d attackmethod=%-3d packagestatus=%-3d "
				               "livesquads=%-3d raidentries=%d branch=%s\n",
				        p,(int)Todays_Packages[p].attackmethod,
				        (int)Todays_Packages[p].packagestatus,sq,
				        Todays_Packages[p].raidnumentries?1:0,
				        Todays_Packages[p].attackmethod>=Profile::AM_LWPACKS
				          ? (Todays_Packages.localplayer==NAT_RAF?"RAFDetectLW":"LWDetectLW")
				          : (Todays_Packages.localplayer==NAT_RAF?"RAFDetectRAF":"LWDetectRAF"));
			}
			for (int p=0;p<Profile::MAX_PACKS;p++) {
				if (Todays_Packages[p].attackmethod < Profile::AM_LWPACKS) continue;
				int ms = Todays_Packages[p].squadlist;
				for (int s=0;s<ms;s++) {
					if (!Todays_Packages[p][s].instance) continue;
					SAGairgrp* as = Persons2::ConvertPtrUID(Todays_Packages[p][s].instance);
					fprintf(stderr,"[detect]     LWpack=%d squad=%-2d status=%-3d method=%-3d "
					               "detected=%d numacleft=%-3d alt=%.0f\n",
					        p,s,(int)Todays_Packages[p][s].status,
					        (int)Todays_Packages[p][s].method,
					        (int)Todays_Packages[p][s].squaddetected,
					        (int)Todays_Packages[p][s].numacleft,
					        as ? (double)as->World.Y : -1.0);
				}
			}
			fflush(stderr);
		}
	}
#endif

	{for (int p=0;p<Profile::MAX_PACKS;p++)
		if (Todays_Packages[p].raidnumentries)
			for (int r=0;Todays_Packages[p].raidnumentries[r].squadliststart!=Profile::RNEC_LISTVALISLASTREC;r++)
				if (Todays_Packages[p].raidnumentries[r].detector)
					Todays_Packages[p].raidnumentries[r].detector=Profile::NOWLOST;
	}
	for (int p=0;p<Profile::MAX_PACKS;p++)
	{	DEBUGACPACKNUM=p;
		for (int s=0,ms=Todays_Packages[p].squadlist;s<ms;s++)
			if (Todays_Packages[p][s].instance)
			{
				DEBUGSQNUM=s;
				SAGairgrp* as=Persons2::ConvertPtrUID(Todays_Packages[p][s].instance);
				as->MoveSAG(p,s);
				Todays_Packages[p][s].fuelleft-=as->FuelUse(as->World,as->vel.Evaluate(),SECSPERSAGFRAME);
				if(Todays_Packages[p][s].fuelleft < 0)
					Todays_Packages[p][s].fuelleft = 0;
				as->DecideSAG(p,s);
				DEBUGMOVECODE=0x102;

				int re=Todays_Packages[p].GetRaidIndFromSquadEntry(s);
				bool changeaccel;
				if (Todays_Packages[p][s].instance)
				{
					if (Todays_Packages[p].attackmethod>=Profile::AM_LWPACKS)
						changeaccel=DetectLW->SetDetectionLevel(p,s,re,as);
					else
						changeaccel=DetectRAF->SetDetectionLevel(p,s,re,as);
#if BOB_LINUX
					if (getenv("BOB_TRACE_DETECT")) {
						static long nLW = 0, nRAF = 0, nDet = 0, nAccel = 0, tick = 0;
						if (Todays_Packages[p].attackmethod>=Profile::AM_LWPACKS) nLW++; else nRAF++;
						if (Todays_Packages[p][s].squaddetected) nDet++;
						if (changeaccel) nAccel++;
						++tick;
						if (tick % 500 == 0) {
							fprintf(stderr,"[detect] dispatches=%ld LWbranch=%ld RAFbranch=%ld "
							               "squaddetected=%ld changeaccel=%ld\n",
							        tick,nLW,nRAF,nDet,nAccel);
							fflush(stderr);
						}
					}
#endif
					if (changeaccel)
						if (Todays_Packages[p].attackmethod<=Profile::AM_RECON)
							if (reqacceltype<Campaign::ACCEL_RECONNSPD)
								reqacceltype=Campaign::ACCEL_RECONNSPD;
							else
							{}
						else
							if (reqacceltype<Campaign::ACCEL_RAIDSPD)
								reqacceltype=Campaign::ACCEL_RAIDSPD;
							else
							{}
				}
			}
			
			DEBUGMOVECODE=0x103;
			if (Todays_Packages[p].raidnumentries && Todays_Packages[p].packagestatus!=Profile::PS_COMPLETE)
				for (int r=0;Todays_Packages[p].raidnumentries[r].squadliststart!=Profile::RNEC_LISTVALISLASTREC;r++)
					if (Todays_Packages[p].raidnumentries[r].detector!=Profile::UNDETECTED
						|| (Todays_Packages[p].attackmethod<Profile::AM_LWPACKS)==(Todays_Packages.localplayer==NAT_RAF)
						)
					{
						int s=Todays_Packages[p].raidnumentries[r].squadliststart;
						SAGairgrp* as=Persons2::ConvertPtrUID(Todays_Packages[p][s].instance);
						Todays_Packages[p].raidnumentries[r].prevpositions[3]=Todays_Packages[p].raidnumentries[r].prevpositions[2];
						Todays_Packages[p].raidnumentries[r].prevpositions[2]=Todays_Packages[p].raidnumentries[r].prevpositions[1];
						Todays_Packages[p].raidnumentries[r].prevpositions[1]=Todays_Packages[p].raidnumentries[r].prevpositions[0];
						Todays_Packages[p].raidnumentries[r].prevpositions[0].X=as->World.X;
						Todays_Packages[p].raidnumentries[r].prevpositions[0].Z=as->World.Z;
						if (Todays_Packages[p].raidnumentries[r].prevpositions[0].Y!=-1)
							Todays_Packages[p].raidnumentries[r].prevpositions[0].Y=MMC.currtime;
						if (Todays_Packages[p].raidnumentries[r].prevpositions[0].Y-Todays_Packages[p].raidnumentries[r].prevpositions[1].Y>15*SECSPERMIN)
						if ((Todays_Packages[p].raidnumentries[r].raidnum&31)==(MMC.currtime/SECSPERSAGFRAME))
							Node_Data.intel.AddMessage(IntelMsg::HIGH_SPOTTING_LW_WOMAN,AS_NOTSWITCH,SCRIPT_RAIDUPDATE   ,Todays_Packages[p][s].instance,Todays_Packages[p][s].instance,TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p].CountRaid(s)));

				}
		
	}
	if (MMC.curracceltype>MMC.ACCEL_NORMAL)
	{
		MMC.curracceltype=reqacceltype;
		MMC.curraccelrate=MMC.accelrates[reqacceltype];
	}
#ifndef NDEBUG

#endif

}
void	SAGairgrp::MoveSAG(int p,int s)
{
	if (Todays_Packages[p][s].numacleft > Todays_Packages[p][s].numacoriginal)
		INT3 ;
	DEBUGMOVECODE=movecode.Evaluate();
	switch (movecode.Evaluate())
	{
	case	AUTOSAG_WAITTAKEOFF:	SAGMovementWaitTakeOff(p,s);		break;	
	case	AUTOSAG_TAKEOFF:		SAGMovementTakeOff(p,s);			break;
	case	AUTOSAG_FOLLOWWP:		SAGMovementFollowWP(p,s);			break;
	case	AUTOSAG_FOLLOWWPHOME:	SAGMovementFollowWP(p,s);			break;
	case	AUTOSAG_LANDING:		SAGMovementLanding(p,s);			break;
	case	AUTOSAG_REFUELLING:		SAGMovementLanded(p,s);				break;
	case	AUTOSAG_PRECOMBAT:		SAGMovementPreCombat(p,s);			break;
	case	AUTOSAG_COMBAT:			SAGMovementCombat(p,s);				break;
	case	AUTOSAG_COMBATCIRCLES:	SAGMovementCombatCircles(p,s);		break;
	case	AUTOSAG_POSTCOMBAT:		SAGMovementPostCombat(p,s);			break;
	case	AUTOSAG_BOMBAPPROACH:	SAGMovementBombingApproach(p,s);	break;
	case	AUTOSAG_BOMB:			SAGMovementBombing(p,s);			break;
	case	AUTOSAG_TRACKEXPFOLLOW:	SAGMovementTrackExpanded(p,s);		break;
	case	AUTOSAG_TRACKEXPCOMBAT:	SAGMovementTrackExpandedCombat(p,s);break;
	case	AUTOSAG_DESTROYED:		SAGMovementDestroyed(p,s);			break;
	case	AUTOSAG_LAST:			SAGMovementLanded(p,s);			break;
	}
	DEBUGMOVECODE=0x100;
}
void	SAGairgrp::DecideSAG(int p,int s)
{
	DEBUGMOVECODE=-movecode.Evaluate();
	switch (movecode.Evaluate())
	{
	case	AUTOSAG_WAITTAKEOFF:	SAGDecisionWaitTakeOff(p,s);		break;	
	case	AUTOSAG_TAKEOFF:		SAGDecisionTakeOff(p,s);			break;
	case	AUTOSAG_FOLLOWWP:		SAGDecisionFollowWP(p,s);			break;
	case	AUTOSAG_FOLLOWWPHOME:	SAGDecisionFollowWP(p,s);			break;
	case	AUTOSAG_LANDING:		SAGDecisionLanding(p,s);			break;
	case	AUTOSAG_REFUELLING:		SAGDecisionLanded(p,s);				break;
	case	AUTOSAG_PRECOMBAT:		SAGDecisionPreCombat(p,s);			break;
	case	AUTOSAG_COMBAT:			SAGDecisionCombat(p,s);				break;
	case	AUTOSAG_COMBATCIRCLES:	SAGDecisionCombatCircles(p,s);		break;
	case	AUTOSAG_POSTCOMBAT:		SAGDecisionPostCombat(p,s);			break;
	case	AUTOSAG_BOMBAPPROACH:	SAGDecisionBombingApproach(p,s);	break;
	case	AUTOSAG_BOMB:			SAGDecisionBombing(p,s);			break;
	case	AUTOSAG_TRACKEXPFOLLOW:	SAGDecisionTrackExpanded(p,s);		break;
	case	AUTOSAG_TRACKEXPCOMBAT:	SAGDecisionTrackExpandedCombat(p,s);break;
	case	AUTOSAG_DESTROYED:		SAGDecisionDestroyed(p,s);			break;
	case	AUTOSAG_LAST:			SAGDecisionLanded(p,s);			break;
	}
	DEBUGMOVECODE=0x101;
}

void	SAGAirstruc::SAGMovementWaitTakeOff()
{
}
void	SAGairgrp::SAGMovementWaitTakeOff(int p,int s)
{
}
void	SAGAirstruc::SAGDecisionWaitTakeOff()
{
	if (timeofday>=waypoint->ETA)
	{
		movecode=AUTOSAG_TAKEOFF;
		WayPointPtr w=waypoint;
		if (w->skipunder==UID_NULL)
			w=w->next;
		else
		{
			while (w->wpname!=WPNAME_BombRendezvous && w->wpname!=WPNAME_EscRendezvous)
				w=w->next;
			if ((duty&PACK_AM_MASK)==PACK_AM_RETURN)
				while (w->wpname!=WPNAME_EscDisperse)
					w=w->next;
			else
				if (duty>=PACK_AM_ESCORT)
					while (w->wpname!=WPNAME_EscRendezvous)
						w=w->next;
		}
		waypoint=w;
		
	}
}
void	SAGairgrp::SAGDecisionWaitTakeOff(int p,int s)
{	
	int remainingtime=MMC.currtime-Todays_Packages[p][s].takeofftime;
	if (remainingtime>-SECSPERSAGFRAME)
	{
		int a,b;
		SquadNum sq;
#if defined(BOB_LINUX)
		if (getenv("BOB_TRACE_FUEL")) {
			int fa=0, fb=0;
			int ac = (int)Todays_Packages[p][s].Squadron().AcType();
			bool fuelok = Todays_Packages[p].CalcFuel(s,-3,UID_NULL,fa,fb);
			fprintf(stderr,"[fuel] pack %d sq %d actype=%d %s CalcFuel=%d (a=%d b=%d) takeoff=%d currtime=%d\n",
				p, s, ac, ac==(int)PT_ME109 ? "ME109(exempt)" : "checked", (int)fuelok, fa, fb,
				(int)Todays_Packages[p][s].takeofftime, (int)MMC.currtime);
		}
#endif
		if (Todays_Packages[p][s].Squadron().AcType()!=PT_ME109 && !Todays_Packages[p].CalcFuel(s,-3,UID_NULL,a,b))
		{
			sq=Todays_Packages[p][s].squadnum;
			movecode=AUTOSAG_LAST;
			movecode=AUTOSAG_LAST;
			Todays_Packages[p].SquadComplete(s);
			if (Todays_Packages[p].squadlist.AllMainInStatus(Profile::PS_COMPLETE))
			{

				if ((Todays_Packages[p].attackmethod<Profile::AM_LWPACKS)==(Todays_Packages.localplayer==NAT_RAF))
					Todays_Packages.MessageBoxFuelWarning(p);
				{for (int s=0,m=Todays_Packages[p].squadlist;s<m;s++)
					if (Todays_Packages[p][s].status!=Profile::PS_COMPLETE)
					{
						Todays_Packages[p].SquadComplete(s);
				}	}
				Todays_Packages[p].PackageComplete();
			}
		}
		else
		{
			if (Todays_Packages[p].attackmethod>=Profile::AM_LWPACKS)
				Node_Data.intel.AddMessage(IntelMsg::HIGH_FLIGHT_LW,AS_TAKEOFF,SCRIPT_LWTAKINGOFF  ,uniqueID.count,UID_NULL,TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p][s].numacleft));
			else
				Node_Data.intel.AddMessage(IntelMsg::HIGH_FLIGHT_WOMAN,AS_TAKEOFF,SCRIPT_RAFTAKINGOFF  ,uniqueID.count,UID_NULL,TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p][s].numacleft));
			if (Todays_Packages[p][0].diaryentry == -1)
			{
				for (int s=0,max=Todays_Packages[p].squadlist;s<max;s++)
					MMC.thisweekreview.Note(Todays_Packages[p][s].Squadron().AcType(),PeriodReview::SORTIES,Todays_Packages[p][s].numacoriginal);
				Squad_Diary.CreateEntry(Todays_Packages,p);
			}

			movecode=AUTOSAG_TAKEOFF;
			Todays_Packages[p].packagestatus=Profile::PS_TAKINGOFF;
			Todays_Packages[p][s].SetStatus(Profile::PS_TAKINGOFF);
		
			World=Persons2::ConvertPtrUID(Todays_Packages[p][s].takeoffwp)->World;
		}
	}
}
void	SAGAirstruc::SAGMovementTakeOff()
{
 	Move().AutoTakeOff();
	if(ai.ManStep == PHASE2)
		ai.ManStep = PHASE3;
	if(PatchAppropriate())
	{
		if (duty>=PACK_AM_ESCORT)
			PatchGroupAndAnim(&TakeOff_FormationWing.formationtype,&TakeOff_FormationSquad.formationtype,4);	
		else
			PatchGroupAndAnim(&TakeOff_FormationWing.formationtype,&TakeOff_FormationSquad.formationtype);	
	}
}
void	SAGairgrp::SAGMovementTakeOff(int p,int s)
{
}
void	SAGAirstruc::SAGDecisionTakeOff()
{
}

void	SAGairgrp::SAGDecisionTakeOff(int p,int s)
{
	int	remainingtime=MMC.currtime-(Todays_Packages[p][s].takeofftime+SECSPERMIN*2);
	if (remainingtime>=0)
	{
		if (Todays_Packages[p].attackmethod < Profile::AM_LWPACKS)
			Node_Data.intel.AddMessage(IntelMsg::HIGH_FLIGHT_WOMAN,AS_NOTSWITCH,SCRIPT_GC_AIRBORNE  ,uniqueID.count,UID_NULL,TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p][s].numacleft));
		movecode=AUTOSAG_FOLLOWWP;
		Todays_Packages[p][s].SetStatus(Profile::PS_FORMING);
		if (	!Todays_Packages[p].squadlist.AnyInStatus(Profile::PS_TAKINGOFF)	)
			Todays_Packages[p].packagestatus=Profile::PS_FORMING;

		info_waypoint* wp=Persons2::ConvertPtrUID(Todays_Packages[p][s].takeoffwp);
		UniqueID nextwp=wp->NextWP(s);
		if (Todays_Packages[p][s].method>Profile::AM_DETACHED)
		{
			wp=Persons2::ConvertPtrUID(nextwp);
			nextwp=wp->NextWP(s);
		}
		if (Todays_Packages[p][s].method>Profile::AM_RETURNESCORT)
		{
			do{
				nextwp=wp->NextWP(s);
				wp=Persons2::ConvertPtrUID(nextwp);
			}while (	wp->uid.Evaluate()!=-SGR_WPP_EscDisperse
					&&	wp->uid.Evaluate()!=-SGR_WPP_BombDisperse);
		}
		wpref=nextwp;
		assert (wpref);

		World.Y=METRES200;
		position.MakeAbsWorldPos(World.Y);
		position[0][0]=World.X;
		position[0][2]=World.Z;
		SAGMovementFollowWP(p,s,remainingtime);

	}
}

bool	info_grndgrp::GetCruiseToWp(int seconds,bool escortfighter,bool ignorerange,
					int& travel,info_waypoint* &wp,	WaypointOffsetSub& wos
									
									)
{
	assert(wpref==0 || wpref>10);
	wp=Persons2::ConvertPtrUID(wpref);

	AirStruc::GenWaypointOffsetSub(FormationTypeIndex(form.Evaluate()),wos,escortfighter);
	despos=wp->World;
	despos.Y+=wos.deltavert;
	int	dtime=wos.deltatime;
	InterceptandRange(&despos);
	AirStruc::ModifyHdgRangeForFormation(wos.deltahori);
	Range-=Math_Lib.AbsSign(SLong(wos.deltahori));
	if (!ignorerange && wp->range.Evaluate()!=ENABLE_COMPLEX_VAL) 
		Range-=wp->range.Evaluate();
	ANGLES reqpi=PitchIntercept;
	int vel=GetCruiseAt(World,PitchIntercept);
	if (wp->etas.Evaluate()!=ENABLE_COMPLEX_VAL)
	{
		int duration=wp->etas.Evaluate()-(MMC.currtime+dtime/100);
		if (duration>0 && Range>0 )
		{
			int reqvel=Range/duration;
			int	maxvel,minvel=GetMinCruiseVel(vel,&maxvel);
				if (reqpi==PitchIntercept)
					if (reqvel<maxvel && reqvel>minvel)
						vel=reqvel;
					else
						if (reqvel<maxvel)
							reqvel=maxvel;
						else
							reqvel=minvel;
				else
					if (reqvel<vel)
					{
						if (reqvel<minvel)
							reqvel=minvel;
						PitchIntercept=Angles(PitchIntercept+(vel-reqvel)/30);
						vel=reqvel;
					}
			
		}
	}
	Range-=Math_Lib.AbsSign((SLong)wos.deltahori);
	if (!attitude.complex)
		attitude=new RotExpr;
	attitude[1]=HdgIntercept;
	attitude[2]=PitchIntercept;
	this->vel=vel;
	this->hdg=HdgIntercept;
	if (reqpi>PitchIntercept)
		Range-=(despos.Y-World.Y);
	if (Range<0)
		Range=0; 
	travel=seconds*vel;
	return (travel<=Range);
}
int	info_grndgrp::CruiseToWp(int seconds,bool escortfighter,bool ignorerange)
{
	int	travel;
	info_waypoint* wp;
	WaypointOffsetSub wos;
	if (!wpref)
		return 0;
	assert(wpref>10);

	if (!GetCruiseToWp(seconds,escortfighter,ignorerange,	travel,wp,wos))
	{
		int	ptype=type.Evaluate();
		if (ptype>SQ_LW_START)
			NOP;

		World.X=despos.X;
		World.Z=despos.Z;
		seconds-=Range/vel;
		wp=Persons2::ConvertPtrUID(wp->nextwp);
		if (wp && wp->World.Y!=+ENABLE_COMPLEX_VAL)
			InterceptandRange(&wp->World);
		this->hdg=HdgIntercept;
		double s,c;
		Math_Lib.high_sin_cos(HdgIntercept,s,c);
		World.X+=c* wos.deltahori;
		World.Z-=s* wos.deltahori;
		position.MakeAbsWorldPos(World.Y);
		position[0][0]=World.X;
		position[0][2]=World.Z;
	assert(wpref==0 || wpref>10);
		return seconds;
	}
	else
	{
		Float sh,ch,sp,cp;
		Math_Lib.high_sin_cos(HdgIntercept,sh,ch);
		Math_Lib.high_sin_cos(PitchIntercept,sp,cp);
		World.Y+=travel*sp;
		travel*=cp;
		World.Z+=travel*ch;
		World.X+=travel*sh;
		position.MakeAbsWorldPos(World.Y);
		position[0][0]=World.X;
		position[0][2]=World.Z;
	assert(wpref==0 || wpref>10);
		return 0;
	}
}

int	info_grndgrp::GetCruiseAt(Coords3D& pos,ANGLES& pitchintercept)
{
	int	ptype=type.Evaluate();
	if (ptype>SQ_BR_START)
		ptype=Node_Data[SquadNum(ptype)].AcType();
#if BOB_LINUX
	if ((unsigned)ptype>=(unsigned)PT_BADMAX) {
		if (bobTraceSag())
			fprintf(stderr,"[sag] CLAMP GetCruiseAt this=%p garbage_ptype=%d deaded=%d deadtime=%d size=%d uid=%d\n",
				(void*)this,(int)type.Evaluate(),(int)Status.deaded,(int)Status.deadtime,
				(int)Status.size,(int)uniqueID.count);
		ptype=0;
	}
#endif
	PlaneInit* pi=Plane_Type_Translate[ptype];
	WheeledType* wi=(WheeledType*)pi;
	DumbPlaneType* dp=(DumbPlaneType*)wi;
	if (&pitchintercept!=NULL && pitchintercept>ANGLES_1Deg)
	{
		pitchintercept=wi->bestclimbpitch;
		pitchintercept = Angles(SWord(FP(pitchintercept) * (1.0 - FP(pos.Y) / FP(dp->abs_ceiling))));
		return	wi->bestclimbvel/VEL_1CMS;
	}
	else
		return wi->cruisevel/VEL_1CMS;
}
int	info_grndgrp::GetMinCruiseVel(int cuisevel,int* getmaxaswell)
{
 	int	ptype=type.Evaluate();
	if (ptype>SQ_BR_START)
		ptype=Node_Data[SquadNum(ptype)].AcType();
#if BOB_LINUX
	if ((unsigned)ptype>=(unsigned)PT_BADMAX) ptype=0;
#endif
	PlaneInit* pi=Plane_Type_Translate[ptype];
	WheeledType* wi=(WheeledType*)pi;
	DumbPlaneType* dp=(DumbPlaneType*)wi;
	if (getmaxaswell)
	{
		*getmaxaswell=(wi->maxvel*2/VEL_1CMS+cuisevel)/3;
	}
	if (ptype==PT_ME109 || ptype==PT_ME110)
		return (wi->minvel*4/VEL_1CMS+cuisevel)/5;
	else
		return (wi->minvel*2/VEL_1CMS+cuisevel)/3;


}
int	info_grndgrp::GetMinVel(int* getmaxaswell)
{
 	int	ptype=type.Evaluate();
	if (ptype>SQ_BR_START)
		ptype=Node_Data[SquadNum(ptype)].AcType();
#if BOB_LINUX
	if ((unsigned)ptype>=(unsigned)PT_BADMAX) ptype=0;
#endif
	PlaneInit* pi=Plane_Type_Translate[ptype];
	WheeledType* wi=(WheeledType*)pi;
	DumbPlaneType* dp=(DumbPlaneType*)wi;
	if (getmaxaswell)
		*getmaxaswell=wi->maxvel/VEL_1CMS;
	return wi->minvel/VEL_1CMS;
}


int	SAGairgrp::FuelUse(Coords3D& pos,int velumcs,int timesecs)
{
	int rate = 0;
	switch(movecode)
	{
		case	AUTOSAG_FIRST:			rate = 0;	break;
		case	AUTOSAG_FOLLOWWPHOME:	rate = 75;	break;
		case	AUTOSAG_REFUELLING:		rate = 0;	break;
		case	AUTOSAG_COMBATCIRCLES:	rate = 100;	break;
		case	AUTOSAG_POSTCOMBAT:		rate = 75;	break;
		case	AUTOSAG_BOMBAPPROACH:	rate = 75;	break;
		case	AUTOSAG_DESTROYED:		rate = 0;	break;
		case	AUTOSAG_TRACKEXPFOLLOW:	rate = 0;	break;
		case	AUTOSAG_TRACKEXPCOMBAT:	rate = 0;	break;
		case	AUTOSAG_LAST:			rate = 0;	break;
		case	AUTOSAG_WAITTAKEOFF:   	rate = 0;	break;
		case	AUTOSAG_TAKEOFF:		rate = 90;	break;
		case	AUTOSAG_FOLLOWWP:		rate = 75;	break;
		case	AUTOSAG_LANDING:		rate = 10;	break;
		case	AUTOSAG_PRECOMBAT: 		rate = 100;	break;
		case	AUTOSAG_COMBAT:			rate = 100;	break;
		case	AUTOSAG_BOMB:			rate = 75;	break;
		case	AUTOSAG_DEATHGLIDE:		rate = 0;	break;
	}
	
	int	ptype=type.Evaluate();
	if (ptype>SQ_BR_START)
		ptype=Node_Data[SquadNum(ptype)].AcType();
#if BOB_LINUX
	if ((unsigned)ptype>=(unsigned)PT_BADMAX) ptype=0;
#endif
	PlaneInit* pi=Plane_Type_Translate[ptype];
	WheeledType* wi=(WheeledType*)pi;
	DumbPlaneType* dpt = (DumbPlaneType*)wi;
	PlaneType* pt = (PlaneType*)dpt;

	int usage = wi->fuelaboff * timesecs * rate;

	if(pt->version == 2)
		usage = (usage * 65) / 100;

	return(usage);	
}

bool	SAGairgrp::SendFighterPatrols(UniqueID packtrg,UniqueID instance,int pt,int st)
{
	for (int pp=0;pp<Profile::MAX_PACKS;pp++)
		if (	Todays_Packages[pp].attackmethod==Profile::AM_PATROL 
			&&	Todays_Packages[pp].packagestatus==Profile::PS_TARGETAREA 
			&&	packtrg == (UniqueID)Todays_Packages[pp].packagetarget[0]
			)
		{
			Todays_Packages[pp].packagestatus=Profile::PS_DETAILRAID;
			Todays_Packages[pp].packagetarget[1]=instance;
			for (int sp=0,spmax=Todays_Packages[pp].squadlist;sp<spmax;sp++)
			{	
				Todays_Packages[pp][sp].status=Profile::PS_DETAILRAID;
				info_airgrpPtr ag=Persons2::ConvertPtrUID(Todays_Packages[pp][sp].instance);
				ag->movecode=AUTOSAG_PRECOMBAT;
				int ns=-1;
				if (Todays_Packages[pt][st].status>=Profile::PS_ACTIVE_MAX)
					for (st=Todays_Packages[pt].squadlist.Max()-1;st>=0;st--)
						if (Todays_Packages[pt][st].status<Profile::PS_ACTIVE_MAX && Todays_Packages[pt][st].status>Profile::PS_TAKINGOFF)
							instance=Todays_Packages[pt][ns=st].instance;
				if (ns==-1 && st==-1)
				{INT3;}
				else
					ag->target=instance;
			}
			return true;
		}
	return false;
}

void	info_grndgrp::AutoFollowWP(TargetConvoy* c)
{
	info_waypoint* wp=Persons2::ConvertPtrUID(wpref);
	if (wp->World.Y==+ENABLE_COMPLEX_VAL)
		wp->position.EvalW(wp->World);
	int sparesecs=SECSPERSAGFRAME;
	if ((sparesecs=CruiseToWp(sparesecs,false))!=0)
	{
		info_waypoint* wp=Persons2::ConvertPtrUID(wpref);
		wpref=wp->nextwp;
		c->wpnum++;
		if (wpref==UID_NULL)
		{
			movecode=AUTO_NOPPILOT;

		}
	}
	c->X=World.X;
	c->Z=World.Z;

}
void	SAGAirstruc::SAGMovementFollowWP()
{
	Move().AutoFollowWp();
	if(PatchAppropriate())
		PatchGroupAndAnim();
}
void	SAGairgrp::SAGMovementFollowWP(int p,int s)
{
	SAGMovementFollowWP(p,s,SECSPERSAGFRAME);
}

info_airgrp*	SAGairgrp::GetValidEscortee(int p,int s)
{
	info_airgrp* escortee=NULL;
	bool	amwingsquad=false;
	int es=-1;
	{	
 		UniqueID lu=UID_NULL;
		if (s!=0)
			if (leader.Evaluate()!=ENABLE_COMPLEX_VAL && leader.Evaluate()!=UID_NULL)
			{
				lu=UniqueID(leader.Evaluate());
				if (Todays_Packages[p][s].squadnum==Todays_Packages[p][s-1].squadnum)
					if (!(	(Todays_Packages[p][s].method&Profile::AM_GROUPMASK)==Profile::AM_ATTACHED
						||	(Todays_Packages[p][s].method&Profile::AM_GROUPMASK)==Profile::AM_RETURNESCORT	
						))
						amwingsquad=true;
				for (es=0;Todays_Packages[p][es].instance!=lu;es++)
					assert (es!=s,"Escortee must be before escort");
			}
		if (lu)
			escortee=Persons2::ConvertPtrUID(lu);
	}

	if (escortee && escortee->movecode.Evaluate()!=movecode.Evaluate()	)
		escortee=NULL;
	if (escortee && Todays_Packages[p][es].status!=Todays_Packages[p][s].status	)
		escortee=NULL;
	UniqueID wpu=wpref;
	if (wpu==UID_NULL && escortee!=NULL)
		NOP;
	assert (wpref==0 || wpref>10);
	if (escortee && wpu!=escortee->wpref && Todays_Packages[p][s].Squadron().AcType()==PT_ME109)
	{
		info_waypoint* wp=Persons2::ConvertPtrUID(wpu);
		if (wp->uid.Evaluate()==-SGR_WPC_FighterLimit)
			escortee=NULL;
	}

	if (escortee)
	forever
	{
		info_waypoint* wp=Persons2::ConvertPtrUID(wpu);
		if (!wp)
		{
			escortee=NULL;
			break;
		}
		else
		if (!amwingsquad)
			if (	(wp->applygroup.Evaluate()!=ENABLE_COMPLEX_VAL)
				||	(wp->applyflight.Evaluate()!=ENABLE_COMPLEX_VAL)
				||	(wp->uid.Evaluate()==-SGR_WPP_EscRendezvous && (Todays_Packages[p][s].method&Profile::AM_GROUPMASK)!=Profile::AM_LWPACKS)
				||	(wp->uid.Evaluate()==-SGR_WPP_BombRendezvous)
				||	(wp->uid.Evaluate()==-SGR_WPC_FighterLimit && Todays_Packages[p][s].Squadron().AcType()==PT_ME109)
				)
			{
				escortee=NULL;
				break;
			}
			else
			{}
		else
			if (	wp->applygroup.Evaluate()!=ENABLE_COMPLEX_VAL
				)

 			{
				escortee=NULL;
				break;
			}

		if (wpu!=escortee->wpref)
		{
			wpu=wp->NextWP(s,Todays_Packages[p][s].WaveNum());
			wp=Persons2::ConvertPtrUID(wpu);
		}
		else
		{
			wpref=wpu;
			assert (wpref || Todays_Packages[p][s].method<Profile::AM_RETURNESCORT);
			break;
		}
	}
	return	escortee;
}
int DEBUGWPACTION;
void	SAGairgrp::SAGExecuteWaypoint(int p,int s)
{	
	info_waypoint* wp=Persons2::ConvertPtrUID(wpref);
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_SAGWP")) {
		static long _wp = 0;
		fprintf(stderr,"[sagwp] execute #%ld pack=%d squad=%d wpuid=%d status=%d method=%d "
		               "detected=%d attackmethod=%d (AM_INTERCEPT=%d)\n",
		        ++_wp, p, s, (int)wp->uid.Evaluate(), (int)Todays_Packages[p][s].status,
		        (int)Todays_Packages[p][s].method, (int)Todays_Packages[p][s].squaddetected,
		        (int)Todays_Packages[p].attackmethod, (int)Profile::AM_INTERCEPT);
		fflush(stderr);
	}
#endif
	UniqueID nextwpuid=wp->NextWP(s,Todays_Packages[p][s].WaveNum());
	DEBUGWPACTION=-wp->uid.Evaluate();
	switch (wp->uid.Evaluate())
	{
	case -SGR_WPP_BombRendezvous:
	case -SGR_WPP_EscRendezvous:
	{
		Todays_Packages[p][s].SetStatus(Profile::PS_INCOMING);
		if (	Todays_Packages[p].squadlist.AllInStatus(Profile::PS_INCOMING))
			Todays_Packages[p].packagestatus=Profile::PS_INCOMING;
		int	re=Todays_Packages[p].GetRaidIndFromSquadEntry(s);
		if (Todays_Packages[p].attackmethod>=Profile::AM_LWPACKS && Todays_Packages[p][s].squaddetected)
		{
			Node_Data.intel.AddMessage(IntelMsg::HIGH_FLIGHT_WOMAN,AS_RAID_FORMING,SCRIPT_RAIDUPDATE  ,Todays_Packages[p][s].instance,Todays_Packages[p][s].instance,TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p].CountRaid(s)));
			if (!Todays_Packages[p].raidnumentries[re].raidintercepted)
			{
				RAFDirectivesResults::SetRAFIntercept(p,re,false);
				Todays_Packages[p].raidnumentries[re].raidintercepted=true;
			}

		}
	}
	break;
	case -SGR_WPP_IP:
	{

		if (Todays_Packages[p][s].method==Profile::AM_INTERCEPT)
		{
			if ((UniqueID)Todays_Packages[p].packagetarget[0]&(UID_BIT14+UID_BIT15))
			{
				
				while (wp->uid.Evaluate()!=-SGR_WPP_Egress)
				{
					nextwpuid=wp->NextWP(s);
					wp=Persons2::ConvertPtrUID(nextwpuid);
				}
			}
			else
			{
				Squad_Diary.ArrivedAtTarget(Todays_Packages[p][s].diaryentry,&Persons2::ConvertPtrUID(Todays_Packages[p].SquadTarget(s)));
				Todays_Packages[p].packagestatus=Profile::PS_DETAILRAID;
				Todays_Packages[p][s].SetStatus(Profile::PS_DETAILRAID);
			}
		}
		else 
		if (Todays_Packages[p][s].method==Profile::AM_PATROL)
		{
			Squad_Diary.ArrivedAtTarget(Todays_Packages[p][s].diaryentry,&Persons2::ConvertPtrUID(Todays_Packages[p].SquadTarget(s)));
			Todays_Packages[p].packagestatus=Profile::PS_INPOSITION;
			Todays_Packages[p][s].SetStatus(Profile::PS_INPOSITION);
			if (Node_Data[Todays_Packages[p].packagetarget[0]]==Target::TSS_TargetRadar)
				TargetRadarPtr(Node_Data[Todays_Packages[p].packagetarget[0]])->patroller=true;
		}

		else  
		if (Todays_Packages[p][s].method>=Profile::AM_LWPACKS)
		{
			Squad_Diary.ArrivedAtTarget(Todays_Packages[p][s].diaryentry,&Persons2::ConvertPtrUID(Todays_Packages[p].SquadTarget(s)));
			Todays_Packages[p].packagestatus=Profile::PS_TARGETAREA;
			UniqueID targ=Todays_Packages[p].SquadTarget(s);
			if (Todays_Packages[p][s].status!=Profile::PS_TARGETAREA)
			{
				ScriptTables script=SCRIPT_TARGETCONFIRMED;
				if (Todays_Packages.localplayer	== NAT_RAF)
				{
					switch (Persons2::getbandfromUID(targ))
					{
					case CLRadarBAND:
					case CHRadarBAND:
						script=SCRIPT_RDFUNDERATTACK;	
					break;
					case RAF_FighterAFBAND:
						script=SCRIPT_AIRFIELDUNDERATTACK;
					break;
					}
				}
				int targnum=Todays_Packages[p][s].targetindex;
				if (targnum>=0 && Todays_Packages[p].attackmethod!=Profile::AM_RECON)
					Node_Data.intel.AddMessage(IntelMsg::HIGH_FLIGHT_LW_WOMAN,AS_TARG,script  ,uniqueID.count,Todays_Packages[p].packagetarget[targnum],TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p].CountRaid(s)));
			}
			Todays_Packages[p][s].SetStatus(Profile::PS_TARGETAREA);
			


		}
		Todays_Packages[p].RemakeRaidList(true,true);
	}
	break;
	case -SGR_WPP_Egress:
	{
		Todays_Packages[p][s].SetStatus(Profile::PS_OUTGOING);
		movecode=AUTOSAG_FOLLOWWPHOME;
		if (Todays_Packages[p].squadlist.AllInStatus(Profile::PS_OUTGOING))
			Todays_Packages[p].packagestatus=Profile::PS_OUTGOING;
	}
	break;
	case -SGR_WPP_EscDisperse:
	{
		Squad_Diary.SetDisperseTime(Todays_Packages[p][s].diaryentry);

		Todays_Packages[p].RemakeRaidList(false,true);
		UniqueID wpref=UID_NULL;
		if (	Todays_Packages[p][s].method>=Profile::AM_DETACHED	)
			if (Todays_Packages[p][s].method<Profile::AM_RETURNESCORT)
				do{
					wpref=wp->NextWP(s);
					wp=Persons2::ConvertPtrUID(wpref);
				}while (wpref && wp->uid.Evaluate()!=-SGR_WPP_BombDisperse);
			else
			{
				movecode=AUTOSAG_FOLLOWWPHOME;
				Todays_Packages[p][s].status=Profile::PS_OUTGOING;
				if (Todays_Packages[p].squadlist.AllInStatus(Profile::PS_OUTGOING))
					Todays_Packages[p].packagestatus=Profile::PS_OUTGOING;
			}
		if (wpref)
		{
			nextwpuid=wp->NextWP(s);
		}
	}
	break;
	case -SGR_WPP_BombDisperse:
	{
		Squad_Diary.SetDisperseTime(Todays_Packages[p][s].diaryentry);
	}
	break;
	case -SGR_WPC_PatrolE:
	{
		int trgnum=Todays_Packages[p][s].WaveNum();
		UniqueID nextwpref=wp->NextWP(s,trgnum);
		info_waypoint* nextwp=Persons2::ConvertPtrUID(nextwpref);
		if (nextwp->etas.Evaluate()==ENABLE_COMPLEX_VAL)
			nextwp->etas=MMC.currtime+SECSPERHR;

		if (MMC.currtime<nextwp->etas.Evaluate())
		{
			UniqueID sp=Todays_Packages[p].route;
			info_waypointPtr test;
			while (sp && (sp!=wpref))
			{
				test=Persons2::ConvertPtrUID(sp);
				if (test->uid.Evaluate()==-SGR_WPC_PatrolS)
					nextwpuid=sp;
				sp=test->NextWP(s,trgnum);
			}
		}
		else
		{
			Todays_Packages[p][s].SetStatus(Profile::PS_OUTGOING);
			movecode=AUTOSAG_FOLLOWWPHOME;
		}

	}

	break;
	case -SGR_WPC_FighterLimit:
	{
		if (Todays_Packages[p][s].method>=Profile::AM_ESCORTTYPES)
		if (Todays_Packages[p][s].Squadron().AcType()==PT_ME109)
		{	int name;
		Todays_Packages[p][s].submethod=Profile::SubMethod(Todays_Packages[p][s].submethod|Profile::SM_109RETURNING);
			Todays_Packages[p].RemakeRaidList(false,true);
			while (name=wp->uid.Evaluate(),(name!=-SGR_WPP_EscDisperse && name!=-SGR_WPP_BombDisperse))
			{
				nextwpuid=wp->NextWP(s);
				wp=Persons2::ConvertPtrUID(nextwpuid);
			}
			movecode=AUTOSAG_FOLLOWWPHOME;
			Todays_Packages[p][s].SetStatus(Profile::PS_OUTGOING);
			if (leader.Evaluate())
			{
				UniqueID esc=UniqueID(leader.Evaluate());
				if ( !	(	(s>=1 && Todays_Packages[p][s-1].instance==esc && Todays_Packages[p][s-1].squadnum==Todays_Packages[p][s].squadnum)
						||	(s>1 && Todays_Packages[p][s-2].instance==esc && Todays_Packages[p][s-2].squadnum==Todays_Packages[p][s].squadnum)
					)	)
					leader=UID_NULL;
			}
		}
	}

	case -SGR_WPP_DogLeg:
	default:	
	{
		UniqueID wpref2=wp->NextWP(s,SGR_Pack_BlankZero);
		if (wpref2)
		{
			info_waypointPtr	wp2=Persons2::ConvertPtrUID(wpref2);
			if (wp2->uid.Evaluate()==-SGR_WPP_IP && Todays_Packages[p].attackmethod>=Profile::AM_LWPACKS)
			{
				int raidind=Todays_Packages[p].GetRaidIndFromSquadEntry(s);
				Node_Data.intel.AddMessage(IntelMsg::HIGH_FLIGHT_WOMAN,AS_COAST,SCRIPT_NEARTARGET   ,uniqueID.count,Todays_Packages[p].packagetarget[0],TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p][s].numacleft));
				Node_Data.intel.AddMessage(IntelMsg::HIGH_FLIGHT_LW,AS_COAST,SCRIPT_LWNEARTARGET   ,uniqueID.count,Todays_Packages[p].packagetarget[0],TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p][s].numacleft));

				int ti=Todays_Packages[p][s].targetindex;
				if (ti<0)
					ti=0;
				UniqueID packtrg = Todays_Packages[p].packagetarget[ti];
				SendFighterPatrols(packtrg,Todays_Packages[p][s].instance,p,s);
				if (!Todays_Packages[p].raidnumentries[raidind].raidintercepted)
				{
					RAFDirectivesResults::SetRAFIntercept(p,raidind,true);
				}
			}
		}
	}

	}
	if (nextwpuid==UID_NULL)
	{
		movecode=AUTOSAG_LANDING;
		if (Todays_Packages[p].attackmethod>=Profile::AM_LWPACKS)
			Node_Data.intel.AddMessage(IntelMsg::HIGH_FLIGHT_LW,AS_LAND,SCRIPT_GESCHWADERLANDING  ,uniqueID.count,UID_NULL,TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p][s].numacleft));
		else
			Node_Data.intel.AddMessage(IntelMsg::HIGH_FLIGHT_WOMAN,AS_LAND,SCRIPT_RAFLANDING  ,uniqueID.count,UID_NULL,TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p][s].numacleft));

		Todays_Packages[p][s].lastwptime=MMC.currtime;
		Squad_Diary.SetLandingTime(Todays_Packages[p][s].diaryentry);
	}
	else
		wpref=nextwpuid;
	assert (wpref || Todays_Packages[p][s].method<Profile::AM_RETURNESCORT);
	DEBUGWPACTION=0x100;

}

void	SAGairgrp::SAGMovementFollowWP(int p,int s,int sparesecs)
{
#if defined(BOB_LINUX)
	const char* _e206 = getenv("BOB_TRACE_FOLLOWWP");
	const bool _t206 = _e206!=NULL
	                  && Todays_Packages[p].attackmethod>=Profile::AM_LWPACKS;
	const long _every206 = (_e206 && atol(_e206)>1) ? atol(_e206) : 500;
	const double _x0=(double)World.X, _y0=(double)World.Y, _z0=(double)World.Z;
	const int _wpref0=(int)wpref;
#endif
	assert(wpref==0 || wpref>10);
	info_airgrp* escortee=GetValidEscortee(p,s);
	assert(wpref==0 || wpref>10);
	assert (wpref || Todays_Packages[p][s].method<Profile::AM_RETURNESCORT);
	if (escortee==NULL)
	{
		int lastmove=movecode.Evaluate();
		bool isescortfighter=((Todays_Packages[p][s].method&Profile::AM_GROUPMASK)==Profile::AM_ATTACHED);
		if ((sparesecs=CruiseToWp(sparesecs,isescortfighter,false))!=0 && movecode.Evaluate()==lastmove)
		{
	assert(wpref==0 || wpref>10);
			Todays_Packages[p][s].lastwptime=MMC.currtime-sparesecs;
			SAGExecuteWaypoint(p,s);
	assert(wpref==0 || wpref>10);
			sparesecs=CruiseToWp(sparesecs,isescortfighter,true);
	assert(wpref==0 || wpref>10);
			if (sparesecs)
				NOP;
		}
	assert (wpref || Todays_Packages[p][s].method<Profile::AM_RETURNESCORT);
	}
	else
		FlyAsEscort(escortee,p,s);
	assert (wpref || Todays_Packages[p][s].method<Profile::AM_RETURNESCORT);
#if defined(BOB_LINUX)
	if (_t206)
	{
		struct _S206 { int key; unsigned long fp; long calls; };
		static _S206 _tab[64]; static int _n206=0;
		const int _key=p*128+s;
		_S206* e=NULL;
		for (int i=0;i<_n206;i++) if (_tab[i].key==_key) { e=&_tab[i]; break; }
		if (!e && _n206<64) { e=&_tab[_n206++]; e->key=_key; e->fp=~0UL; e->calls=0; }
		if (e)
		{
			e->calls++;
			info_waypoint* _wp=Persons2::ConvertPtrUID(wpref);
			const int _wpuid = _wp ? (int)_wp->uid.Evaluate() : 0;
			unsigned long _fp = (unsigned long)(escortee!=NULL)
			                  + 3UL*(unsigned long)(unsigned)movecode.Evaluate()
			                  + 97UL*(unsigned long)(unsigned)Todays_Packages[p][s].status
			                  + 1009UL*(unsigned long)(unsigned)wpref
			                  + 40009UL*(unsigned long)(unsigned)(_wpuid+4096);
			if (_fp!=e->fp || (e->calls%_every206)==0)
			{
				e->fp=_fp;
				const double _dx=(double)World.X-_x0, _dy=(double)World.Y-_y0, _dz=(double)World.Z-_z0;
				fprintf(stderr,"[followwp] p=%d s=%d call=%ld esc=%d move=%d st=%d meth=%d "
				               "wpref=%d->%d wpuid=%d Range=%ld vel=%d spare=%d "
				               "moved=%.0f alt=%.0fft d2wp=%.0f\n",
				        p,s,e->calls,(int)(escortee!=NULL),(int)movecode.Evaluate(),
				        (int)Todays_Packages[p][s].status,(int)Todays_Packages[p][s].method,
				        _wpref0,(int)wpref,_wpuid,(long)Range,(int)vel.Evaluate(),sparesecs,
				        _dx*_dx+_dy*_dy+_dz*_dz>0.0 ? sqrt(_dx*_dx+_dy*_dy+_dz*_dz) : 0.0,
				        (double)World.Y/30.48,
				        sqrt(((double)despos.X-(double)World.X)*((double)despos.X-(double)World.X)
				            +((double)despos.Z-(double)World.Z)*((double)despos.Z-(double)World.Z)));
				fflush(stderr);
			}
		}
	}
#endif
}

void	SAGairgrp::FlyAsEscort(info_airgrp* escortee,int p,int s)
{
	assert (wpref || Todays_Packages[p][s].method<Profile::AM_RETURNESCORT);
	HdgIntercept=escortee->hdg;
	FormationTypeIndex formationtype=Todays_Packages[p][s].formtype;
	int formationpos = (formationtype&(FORMTYPE_INTERCHILD))>> FORMTYPE_INTERCHILD_SH;
	FormationType* formtype=GetEscortTable(formationtype);
	COORDS3D* np=Formation_xyz(HdgIntercept,formtype,formationpos);
	*np+=escortee->World;
	World=*np;
	position.MakeAbsWorldPos(World.Y);
	position[0][0]=World.X;
	position[0][2]=World.Z;
	this->vel=escortee->vel.Evaluate();
	this->hdg=HdgIntercept;
	assert (wpref || Todays_Packages[p][s].method<Profile::AM_RETURNESCORT);
}



void	SAGAirstruc::SAGDecisionFollowWP()
{
	switch (ai.LastAction())
	{
	case	wpacnoactionno:	return;
	case	wpatakeoffno:						break;
	case	wpacircleno:								break;
	case	wpalandingno:		SetLanding();					break;
	case	wpdisperseno:		SetDisperse();					break;
	case	wpstartloopno:		SetBreakLoop(false);			break;
	case	wpbreakloop:		SetBreakLoop(false);			break;
	case	wpstoploopchkno:	SetBreakLoop(true);				break;				
	case	wpreccyno:									break;
	case	wpartspotno:								break;
	case	wpengagetargetno:									break;
	case	wpattackconvoyno:		movecode=AUTOSAG_BOMB;		break;
	case	wpballoonbustno:		movecode=AUTOSAG_BOMB;		break;
	case	wpbombno:				movecode=AUTOSAG_BOMB;		break;
	case	wpdivebombstraffeno:	movecode=AUTOSAG_BOMB;		break;
	case	wpsecondaryno:			movecode=AUTOSAG_BOMB;		break;
	case	WP_fighterlimit:		FighterLimitWayPoint();		break;
	default:	INT3;											break;
	}
	ai.ManStep = 0;
	manoeuvretime = 0;
	information = IF_OUT_POS;
	ai.LastAction()=wpacnoactionno;
}
void	SAGAirstruc::SetBreakLoop(bool isendofloop)	
{

}
void	SAGAirstruc::SetLanding()
{
	movecode=AUTOSAG_LANDING;
	ai.ManStep = 0;

	Squad_Diary.SetLandingTime(AirStrucPtr(*this)->ai.diaryptr);
}

void	SAGAirstruc::SetDisperse()
{

	Squad_Diary.SetDisperseTime(AirStrucPtr(*this)->ai.diaryptr);
	if (duty>=PACK_AM_ESCORT && duty<=PACK_AM_RETURN)
		NextWayPoint();

}

void	SAGairgrp::SAGDecisionFollowWP(int p,int s)
{
	assert(wpref==0 || wpref>10);
	if (wpref==NULL)
	{
		movecode=AUTOSAG_LANDING;
		Todays_Packages[p].packagestatus=Profile::PS_LANDING;
		Todays_Packages[p][s].SetStatus(Profile::PS_LANDING);

		Squad_Diary.SetLandingTime(Todays_Packages[p][s].diaryentry);
	}
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_SAGSTATUS")) {
		static long _st[64]; static long _n = 0;
		_st[((int)Todays_Packages[p][s].status) & 63]++;
		if ((_n++ % 2000) == 0) {
			fprintf(stderr,"[sagstatus] after %ld decisions:", _n);
			for (int _i = 0; _i < 64; _i++) if (_st[_i]) fprintf(stderr," %d=%ld", _i, _st[_i]);
			fprintf(stderr,"  (PS_DETAILRAID=%d PS_ENEMYSIGHTED=%d)\n",
			        (int)Profile::PS_DETAILRAID, (int)Profile::PS_ENEMYSIGHTED);
			fflush(stderr);
		}
	}
#endif
	if (	Todays_Packages[p][s].status==Profile::PS_DETAILRAID
		||	Todays_Packages[p][s].status==Profile::PS_ENEMYSIGHTED	)
	{
		movecode=AUTOSAG_PRECOMBAT;
		int ti=Todays_Packages[p][s].targetindex;
		if (ti<0)
			ti=0;
		UniqueID tuid=Todays_Packages[p].packagetarget[ti];
		int pt,ps=0,ns=-1;
		Todays_Packages.GetACSquadEntry(tuid,pt,ps);
		if (Todays_Packages[pt][ps].status>=Profile::PS_ACTIVE_MAX)
			for (int ps=Todays_Packages[pt].squadlist.Max()-1;ps>=0;ps--)
				if (Todays_Packages[pt][ps].status<Profile::PS_ACTIVE_MAX && Todays_Packages[pt][ps].status>Profile::PS_TAKINGOFF)
					tuid=Todays_Packages[pt][ns=ps].instance;
		if (ns==-1 && ps==-1)
		{INT3;}
		else
			target=tuid;
	}
	else
	if (Todays_Packages[p][s].status==Profile::PS_TARGETAREA)
	{
		info_waypointPtr wp=Persons2::ConvertPtrUID(wpref);
		if (wp->wpact.Evaluate()==wpbombno || wp->wpact.Evaluate()==wpreccyno )
		{
			movecode=AUTOSAG_BOMBAPPROACH;
		}
	}
	assert(wpref==0 || wpref>10);
}
void	SAGAirstruc::SAGMovementLanding()
{
	if(PatchAppropriate())
	{
		if (duty>=PACK_AM_ESCORT)
			PatchGroupAndAnim(&TakeOff_FormationWing.formationtype,&TakeOff_FormationSquad.formationtype,4);	
		else
			PatchGroupAndAnim(&TakeOff_FormationWing.formationtype,&TakeOff_FormationSquad.formationtype);	
	}

	if((ai.ManStep <= 6) || (ai.ManStep >= 14))
	{
		Move().AutoLanding();
		if( (ai.ManStep == 2) && ((AnyoneInPhaseN(3)) || (AnyoneInPhaseN(4))) )
			ai.ManStep = 1;
	}
	else
	{
		switch(ai.ManStep)
		{
			case 7:
			{
	 			COORDS3D point1, point2;
				GetTakeOffPoint(TP_SQUADRONSTART, point1);
				GetTakeOffPoint(TP_RUNWAYEND, point2);
				InterceptandRange(&point2, &point1);

				SWord deltahdg = HdgIntercept - hdg;
				if((deltahdg < ANGLES_FifthDeg) && (-deltahdg < ANGLES_FifthDeg))
					ai.ManStep = 8;
				else
					hdg += ANGLES_5Deg * Timer_Code.FRAMETIME / 100;
				vel_ = 100000;
				Float sin, cos;
				Math_Lib.high_sin_cos(hdg, sin, cos);
				vel_x = vel_ * sin;
				vel_y = 0;
				vel_z = vel_ * cos;
				NewPosition(false);
				SetFlightParams();
				break;
			}

			case 8:
			{
	 			COORDS3D point1;
				GetTakeOffPoint(TP_SQUADRONSTART, point1);
				InterceptandRange(&point1);

				SWord deltahdg = HdgIntercept - hdg;
				if(deltahdg > ANGLES_90Deg)
					ai.ManStep = 9;
				NewPosition(false);
				SetFlightParams();
				break;
			}

			case 9:
			{
	 			COORDS3D point1, point2;
				GetTakeOffPoint(TP_SQUADRONSTART, point1);
				GetTakeOffPoint(TP_RUNWAYEND, point2);
				InterceptandRange(&point1, &point2);

				vel_ = 100000;
				SWord deltahdg = HdgIntercept - hdg;
				if((deltahdg < ANGLES_FifthDeg) && (-deltahdg < ANGLES_FifthDeg))
				{
					vel_  = 0;
					vel_x = 0;
					vel_y = 0;
					vel_z = 0;
					ai.ManStep = 14;
					SetManoeuvreTime(255);
				}
				else
					hdg += ANGLES_5Deg * Timer_Code.FRAMETIME / 100;
				Float sin, cos;
				Math_Lib.high_sin_cos(hdg, sin, cos);
				vel_x = vel_ * sin;
				vel_y = 0;
				vel_z = vel_ * cos;
				NewPosition(false);
				SetFlightParams();
				break;
			}
		}
	}
}

	
void	SAGairgrp::SAGMovementLanding(int p,int s)
{

}


void	SAGAirstruc::SAGDecisionLanding()
{
}


void	SAGairgrp::SAGDecisionLanding(int p,int s)
{
	if (MMC.currtime-Todays_Packages[p][s].lastwptime>=2*SECSPERMIN)
	{
		movecode=AUTOSAG_REFUELLING;
		World.Y=0;
		position.MakeAbsWorldPos(0);
		position[0][0]=World.X;
		position[0][2]=World.Z;
		Todays_Packages[p][s].SetStatus(Profile::PS_REFUELLING);
		if (Todays_Packages[p].squadlist.AllInStatus(Profile::PS_REFUELLING))
			Todays_Packages[p].packagestatus=Profile::PS_REFUELLING;
		Todays_Packages[p][s].lastwptime=MMC.currtime+GetRefuellingTime(Todays_Packages[p][s].squadnum);
	}

}
void	SAGAirstruc::SAGMovementLanded()
{
}
void	SAGairgrp::SAGMovementLanded(int p,int s)
{	
}
void	SAGAirstruc::SAGDecisionLanded()
{

}
void	SAGairgrp::SAGDecisionLanded(int p,int s)
{
	if (Todays_Packages[p][s].status!=Profile::PS_COMPLETE)
		if (MMC.currtime>=Todays_Packages[p][s].lastwptime)
		{
			if (Todays_Packages[p][s].method==Profile::AM_RECON)
			{
				Diary::RaidGroup* rg=Squad_Diary.GetRaidGroup(Squad_Diary.GetDiaryPtr(Todays_Packages[p][s].diaryentry));	
				if (rg->missresult==MR_RECONCOMPLETED)
				{
					Target& t=Node_Data[Todays_Packages[p].SquadTarget(s)];
					t.falsetargtype=t.truetargtype;
					t.falsepriority=t.truepriority;
					t.knownstatus=t.truestatus;
				}
			}
			movecode=AUTOSAG_LAST;
			Todays_Packages[p].SquadComplete(s);
			Todays_Packages.ChangeMessagesUID(Todays_Packages[p][s].instance,UID_BIT14+((p)<<5)+Todays_Packages[p].GetRaidIndFromSquadEntry(s));

			if (Todays_Packages[p].attackmethod>=Profile::AM_LWPACKS)
				Node_Data.intel.AddMessage(IntelMsg::HIGH_FLIGHT_LW,AS_NOTSWITCH,SCRIPT_GESCHWADERLANDED  ,uniqueID.count,UID_NULL,TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p][s].numacleft));
			else
				Node_Data.intel.AddMessage(IntelMsg::HIGH_FLIGHT_WOMAN,AS_NOTSWITCH,SCRIPT_RAFLANDED  ,uniqueID.count,UID_NULL,TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p][s].numacleft));

			Todays_Packages[p][s].ApplyFlyingLosses(Todays_Packages[p].squadlist.AcBitsSquad(s));
			if (Todays_Packages[p].squadlist.AllInStatus(Profile::PS_COMPLETE))
				Todays_Packages[p].PackageComplete();
		}
		else
		if (MMC.currtime-Todays_Packages[p][s].lastwptime>=SECSPERMIN*5)
		{
			Todays_Packages[p].packagestatus=Profile::PS_REFUELLING;
			Todays_Packages[p][s].SetStatus(Profile::PS_REFUELLING);
		}

}

void	SAGAirstruc::SAGMovementPreCombat()
{
	if(PatchAppropriate())	
		PatchGroupAndAnim();	

	if(!ai.unfriendly)
		movecode = AUTOSAG_FOLLOWWP;
	else
	{
		InterceptandRange(ai.unfriendly);
		SWord bestpitch = CalcBestClimbPitch();
		if(PitchIntercept > bestpitch)
			PitchIntercept = Angles(bestpitch);
		AutoCalcPitch();
		CalcHdgRoll();
		CalcVelAlt();
		CalcXYZVel();

		if(Range < COMBATRANGE)
			movecode = AUTOSAG_COMBAT;

		if(((fly.pModel->FrameCount & 0x1fff) == 0) && (FuelShort(5 * 60 * 100)))
		{
			movecode = AUTOSAG_FOLLOWWP;
			ai.manoeuvre = MANOEUVRE_SCREWYOUGUYSIMGOINGHOME;
			waypoint = waypoint->FindWP(WPNAME_EscDisperse);
		}
	}

	NewPosition();
	SetFlightParams();
}

void	SAGairgrp::SAGMovementPreCombat(int p,int s)
{
	if (target.Evaluate()<0||target.Evaluate()>IllegalBAND)	
		INT3;
	info_airgrpPtr a=Persons2::ConvertPtrUID(UniqueID(target.Evaluate()));
	if(a)
	{
		InterceptandRange(&a->World);
		if (	Todays_Packages[p].packagestatus!=Profile::PS_DETAILRAID
			||	Range>METRES10KM)
		{  
			int	deltaalt=a->World.Y-World.Y;
			if (Range>METRES5000 || deltaalt<FT_2000)
			{
				int vel=GetCruiseAt(World,PitchIntercept)*1.3;
				if (!attitude.complex)
					attitude=new RotExpr;
				attitude[1]=HdgIntercept;
				attitude[2]=PitchIntercept;
				hdg=HdgIntercept;
				int	travel=SECSPERSAGFRAME*vel;
			
				Float sh,ch,sp,cp;
				Math_Lib.high_sin_cos(HdgIntercept,sh,ch);
				Math_Lib.high_sin_cos(PitchIntercept,sp,cp);
				World.Y+=travel*sp;
				travel*=cp;
				World.Z+=travel*ch;
				World.X+=travel*sh;
				position.MakeAbsWorldPos(World.Y);
				position[0][0]=World.X;
				position[0][2]=World.Z;
			}
			else
			{
				World.Y+=FT_800;
			}
		}
	}
	
}
void	SAGAirstruc::SAGDecisionPreCombat()
{
}

UniqueID	SAGairgrp::SelectUnfriendly(int trgpack,int trgraid,int submethod,int& livesqs)
{
	livesqs=0;
	UniqueID target=UID_NULL;
	int sqmin=Todays_Packages[trgpack].RaidNumEntriesMinSq(trgraid);
	int sqmax=Todays_Packages[trgpack].RaidNumEntriesMaxSq(trgraid);
	enum	{O_ESC_U,O_ESC_W,O_ESC_E,O_BMB_U,O_BMB_W,O_BMB_E,O_MAX,
			O_U=0,O_W,O_E,O_M,
			};
	UniqueID options[O_MAX]={UID_NULL};
	UniqueID	sparesq=UID_NULL,escortsq=UID_NULL;
	for (;sqmin<=sqmax;sqmax--)
	{
		info_airgrpPtr p=Persons2::ConvertPtrUID(Todays_Packages[trgpack][sqmax].instance);
		if (	Todays_Packages[trgpack][sqmax].status<Profile::PS_ACTIVE_MAX 
			&&	Todays_Packages[trgpack][sqmax].status>Profile::PS_TAKINGOFF
			&&	Todays_Packages[trgpack][sqmax].numacleft)
		{
			int option=O_ESC_U;
			if (Todays_Packages[trgpack][sqmax].method<Profile::AM_DETACHED)
				option=O_BMB_U;
			info_airgrpPtr iag=(Persons2::ConvertPtrUID(Todays_Packages[trgpack][sqmax].instance));
			if (!iag->OverFrance())
			{
				livesqs++;
				if (iag->target.Evaluate()!=ENABLE_COMPLEX_VAL && iag->target.Evaluate()!=0)
				{
					if (options[option+O_E]==UID_NULL || Math_Lib.rnd()>RND33PC)
						options[option+O_E]=Todays_Packages[trgpack][sqmax].instance;
				}
				else
				if (Todays_Packages[trgpack][sqmax].numacleft!=Todays_Packages[trgpack][sqmax].numacoriginal)
				{
					if (options[option+O_W]==UID_NULL || Math_Lib.rnd()>RND33PC)
						options[option+O_W]=Todays_Packages[trgpack][sqmax].instance;
				}
				else
					if (options[option]==UID_NULL || Math_Lib.rnd()>RND33PC)
						options[option]=Todays_Packages[trgpack][sqmax].instance;
			}
		}
		int possdetachedsurprise=Math_Lib.rnd(Todays_Packages[trgpack].squadlist.Max());
		if (	(Todays_Packages[trgpack][possdetachedsurprise].method&Profile::AM_GROUPMASK)==Profile::AM_DETACHED
			&&	(Todays_Packages[trgpack][possdetachedsurprise].submethod&Profile::SM_109RETURNING)==0
			&&  Todays_Packages[trgpack][possdetachedsurprise].status>Profile::PS_TAKINGOFF
			&&	Todays_Packages[trgpack][possdetachedsurprise].status<Profile::PS_ACTIVE_MAX
			)
		{
 			info_airgrpPtr iag=(Persons2::ConvertPtrUID(Todays_Packages[trgpack][possdetachedsurprise].instance));
			if (iag->target.Evaluate()==ENABLE_COMPLEX_VAL || iag->target.Evaluate()==0)
			{
				iag->movecode=AUTOSAG_PRECOMBAT;
				Todays_Packages[trgpack][possdetachedsurprise].SetStatus(Profile::PS_ENEMYSIGHTED);
				iag->target=uniqueID.count;
			}
		}
	}
	if (livesqs)
	{
		int prim=O_ESC_U;
		int	sec=O_BMB_U;
		if (	(submethod&Profile::SM_NOTFIGHTERS)!=0
			||	((submethod&Profile::SM_NOTBOMBERS)==0 && Math_Lib.rnd()>RND33PC)
			)
		{
			prim=O_BMB_U;
			sec=O_ESC_U;
		}
		{for (int i=prim+O_M-1;i>=prim;i--)
			if (options[i])
				target=options[i];
		}
		if (target==UID_NULL)
		{for (int i=sec+O_M-1;i>=sec;i--)
			if (options[i])
				target=options[i];
		}
	}
	return target;
}

static bool	RunOutOfFightTime(int diaryentry,int enemydiary)
{
	SquadronBase* diary=Squad_Diary.GetDiaryPtr(diaryentry);
	int time=0;
	ULong *timeref=NULL;
	int killcount;
	if (diary->squadnum<SQ_LW_START)
	{
		timeref=&Squad_Diary.GetIntercept(diary)->intercepttime;
		UByte* kills=((Diary::Squadron*)(diary))->kills;
		killcount=kills[0]+kills[1]+kills[2]+kills[3]+kills[4]+kills[5];
	}
	else
	{
		timeref=&Squad_Diary.GetIntercept(Squad_Diary.GetDiaryPtr(enemydiary))->intercepttime;

		UByte* kills=((Diary::Gruppen*)(diary))->kills;
		killcount=kills[0]+kills[1]+kills[2];
		killcount/=3;
	}

	if (timeref)
		if (*timeref)
			time=(MMC.currtime-*timeref);
		else
			*timeref=time=MMC.currtime;
	time+=killcount*30;	
	if (time<10*SECSPERMIN)
		return false;									
	else if (time>15*SECSPERMIN)
		return true;
	else 
	{
		int v=Math_Lib.rnd();
		v=(v&(v>>8)&255);
		if (time+v>15*SECSPERMIN)
			return true;
		else
			return false;								
	}
}
void	SAGairgrp::SAGDecisionPreCombat(int p,int s)
{
	if (target.Evaluate()<0||target.Evaluate()>IllegalBAND)	
		INT3;
	int	livesqs=0;
	info_airgrpPtr a=Persons2::ConvertPtrUID(UniqueID(target.Evaluate()));
	if (type<SQ_LW_START && ItemBase::OverFrance(World))
		a=NULL;
	if (a)
	{
		if (a->type>SQ_LW_START && a->OverFrance())
		{
 			int tp,ts;
			Todays_Packages.GetACSquadEntry(UniqueID(target.Evaluate()),tp,ts);
			int te=Todays_Packages[tp].GetRaidIndFromSquadEntry(ts);
			te=Todays_Packages[tp].RaidNumEntriesMaxSq(te);
			for (;ts<=te;ts++)
			{
				a=Persons2::ConvertPtrUID(Todays_Packages[tp][ts].instance);
				if (a&&!a->OverFrance())
					break;
			}
			if (ts>te)
				a=NULL;
		}
	}
	if (a)
	{
		InterceptandRange(&a->World);
		if (	Todays_Packages[p].packagestatus==Profile::PS_DETAILRAID
			&&	Range<METRES15KM 
			&& s==0)
		{
			int tp,ts;
			Todays_Packages.GetACSquadEntry(UniqueID(target.Evaluate()),tp,ts);
			
			int testrange=METRES15KM;
			if (MMC.Sky.Press0<960)
				testrange*=0.1;
			elseif (MMC.Sky.Press0<950+64)
				testrange=testrange*(MMC.Sky.Press0-950 )/64;
			if (Todays_Packages[p].squadlist.Max()!=1)
				testrange=testrange*(1+Todays_Packages[p].squadlist.Max());
			else
				if (Todays_Packages[p].squadlist[0].numacleft>=3)
					testrange=testrange*(6+Todays_Packages[p].squadlist[0].numacleft)/8;

			if (Todays_Packages[tp].squadlist.Max()==1)
				testrange=testrange*(1+Todays_Packages[tp].squadlist[0].numacleft)/30;
			elseif (Todays_Packages[tp].squadlist.Max()<5)
				testrange=testrange*(3+Todays_Packages[tp].squadlist.Max())/8;
			else
				testrange=testrange*Todays_Packages[tp].squadlist.Max()/5	;
			testrange=testrange*(Todays_Packages[p][s].Squadron().leaderskill+50)/256;
			if (Range<testrange || Math_Lib.rnd((Range*0.0000001)*Range)<int((testrange*0.0000001)*testrange))
			{
				Todays_Packages[p].packagestatus=Profile::PS_ENEMYSIGHTED;
				AccelSwitches as = AS_LARGE_ENGAGEMENT;
				if (Todays_Packages[tp].squadlist <= 2)
					as = AS_SMALL_ENGAGEMENT;		
				
				Squad_Diary.ArrivedAtTarget(Todays_Packages[p][s].diaryentry,&Persons2::ConvertPtrUID(UniqueID(target.Evaluate())));
				bool gotescort=false;
				bool fighterbomber=false;
				for (int ti=0,tim=Todays_Packages[tp].squadlist.Max();ti<tim;ti++)
					if (Todays_Packages[tp][ti].method>Profile::AM_ESCORTTYPES)
						gotescort=true;
					else
						if (	Todays_Packages[tp][ti].method>Profile::AM_LWPACKS
							&&	Todays_Packages[tp][ti].Squadron().AcType()<=PT_JU87	)
							fighterbomber=true;
				if (fighterbomber&&!gotescort)
					if (Math_Lib.rnd()>RND10PC)
					{
						for (int ti=0,tim=Todays_Packages[tp].squadlist.Max();ti<tim;ti++)
							Todays_Packages[tp].StopFighting(ti,Persons2::ConvertPtrUID(Todays_Packages[tp][ti].instance),true);
					}

				Node_Data.intel.AddMessage(IntelMsg::HIGH_ENGAGEMENT_WOMAN,as,SCRIPT_INTERCEPTING  ,Todays_Packages[p][s].instance,Todays_Packages[tp][ts].instance,TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[tp][ts].numacleft));
				Node_Data.intel.AddMessage(IntelMsg::HIGH_ENGAGEMENT_LW,as,SCRIPT_INTERCEPTED  ,Todays_Packages[tp][ts].instance,Todays_Packages[p][s].instance,TargetIndexes(Todays_Packages[tp][ts].squadnum,Todays_Packages[p][s].numacleft));
			}
			else
			{
				int tp,ts;
				Todays_Packages.GetACSquadEntry(UniqueID(target.Evaluate()),tp,ts);
				int re=Todays_Packages[p].GetRaidIndFromSquadEntry(s);
				if (Todays_Packages[p].raidnumentries[re].cantfindsaid)
					Todays_Packages[p].raidnumentries[re].cantfindsaid--;
				else
				{
	 				Node_Data.intel.AddMessage(IntelMsg::HIGH_ENGAGEMENT_WOMAN,AS_NOTSWITCH,SCRIPT_CANTFINDBANDITS2D  ,Todays_Packages[p][s].instance,Todays_Packages[tp][ts].instance,TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[tp][ts].numacleft));
					Todays_Packages[p].raidnumentries[re].cantfindsaid=15;
				}
			}



		}

		int vel=GetCruiseAt(World)*1.3;
		int	travel=SECSPERSAGFRAME*vel;
		livesqs = 1;
		if (Todays_Packages[p].packagestatus!=Profile::PS_DETAILRAID && Range<METRES5000)
		{
			int	deltaalt=a->World.Y-World.Y;
			Coords3D p0,p1;
			p0=World;
			p1=Persons2::ConvertPtrUID(Todays_Packages[p][s].Squadron().homeairfield)->World;
			PlaneTypeSelect pt=Todays_Packages[p][s].Squadron().AcType();
			int tp,ts;
			Todays_Packages.GetACSquadEntry(UniqueID(target.Evaluate()),tp,ts);
			if (	Todays_Packages[p].CalcFuel(&p0,&p1,pt,pt,0)+1000000>Todays_Packages[p][s].fuelleft
				||	Todays_Packages[p][s].fightperiods>17
				) 
			{
				livesqs=0;
			}
			else
			{
				if (Todays_Packages[p][s].status==Profile::PS_DETAILRAID)
				{
					int tr=Todays_Packages[tp].GetRaidIndFromSquadEntry(ts);
					target=SelectUnfriendly(tp,tr,Todays_Packages[p][s].submethod,livesqs);
					Todays_Packages[p][s].status=Profile::PS_ENEMYSIGHTED;
				}
				if (Range<METRES2500 && deltaalt<FT_2000)
				{
					movecode=AUTOSAG_COMBAT;
					if (target.Evaluate()<0||target.Evaluate()>IllegalBAND)	
						INT3;
				}
			}
		}
	}
	if (livesqs==0)
		if (Todays_Packages[p].StopFighting(s,this,true))
		{
			Todays_Packages.ChangeMessagesUID(Todays_Packages[p][s].instance,UID_BIT14+((p)<<5)+Todays_Packages[p].GetRaidIndFromSquadEntry(s));

			Todays_Packages[p][s].ApplyFlyingLosses(Todays_Packages[p].squadlist.AcBitsSquad(s));
			if (Todays_Packages[p].squadlist.AllInStatus(Profile::PS_COMPLETE))
				Todays_Packages[p].PackageComplete();
		}
}

void SAGAirstruc::SAGMovementCombat()
{
	if(PatchAppropriate())
		PatchGroupAndAnim();	
	
	if(!((ai.unfriendly) && (ai.unfriendly->Status.size == AIRSTRUCSIZE)))
	{
		hdg += Angles(ACMAS().CalcHdg ());
		CalcXYZVel();
		NewPosition();
		SetFlightParams();
		movecode = AUTOSAG_FOLLOWWP;
		return;
	}

	AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
	if(!unf->fly.numinsag)
	{
		INT3;
		SetUnfriendly(unf->fly.expandedsag);
	}

	InterceptandRange(unf);

	if((ai.manoeuvre != MANOEUVRE_TURNINGFIGHT) && (ai.manoeuvre != MANOEUVRE_GAINSPEED) && (ai.manoeuvre != MANOEUVRE_GAINSPEED))
	{
		ai.desiredrange = 0;
		ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
		SetManoeuvreTime(1500);
	}

	ai.desiredrange += Timer_Code.FRAMETIME;

	switch(ai.manoeuvre)
	{
		case MANOEUVRE_TURNINGFIGHT:
		{
			SWord MaxRoll = ANGLES_75_5Deg;
			AutoCalcPitch();
			
			SWord reqdeltahdg = hdg - HdgIntercept;
		 	SWord reqroll = FindRequiredRoll(reqdeltahdg, CombatReqBankData);
			if(SWord(reqroll) >  MaxRoll)	reqroll =  MaxRoll;
			if(SWord(reqroll) < -MaxRoll)	reqroll = -MaxRoll;
			SimpleMoveToRoll(reqroll);
			break;
		}

		case MANOEUVRE_LOWALT:
		{
			PitchIntercept = Angles(CalcBestClimbPitch());
			SWord MaxRoll = ANGLES_30Deg;
			AutoCalcPitch();
			SWord reqdeltahdg = hdg - HdgIntercept;
		 	SWord reqroll = FindRequiredRoll(reqdeltahdg, CombatReqBankData);
			if(SWord(reqroll) >  MaxRoll)	reqroll =  MaxRoll;
			if(SWord(reqroll) < -MaxRoll)	reqroll = -MaxRoll;
			SimpleMoveToRoll(reqroll);
			break;
		}

		case MANOEUVRE_GAINSPEED:
		{
			PitchIntercept = ANGLES_350Deg;
			SWord MaxRoll = ANGLES_45Deg;
			AutoCalcPitch();
			SWord reqdeltahdg = hdg - HdgIntercept;
		 	SWord reqroll = FindRequiredRoll(reqdeltahdg, CombatReqBankData);
			if(SWord(reqroll) >  MaxRoll)	reqroll =  MaxRoll;
			if(SWord(reqroll) < -MaxRoll)	reqroll = -MaxRoll;
			SimpleMoveToRoll(reqroll);
			break;
		}

		break;
	}

	hdg += Angles(ACMAS().CalcHdg ());

	ACMAS().SimpleMoveToThrust(100);
	FP fvel = FP(ANGLES_90Deg - SWord(pitch)) / FP(ANGLES_180Deg);
	SLong desvel = classtype->minvel + FP(classtype->maxdivevel - classtype->minvel) * fvel;
	if(vel_ < desvel) 	vel_ += 100 * Timer_Code.FRAMETIME;
	if(vel_ > desvel)	vel_ -= 100 * Timer_Code.FRAMETIME;
	CalcXYZVel();
	NewPosition ();
	SetFlightParams();

	if(!TimeLeft())
	{
		if(World.Y < HIGHESTGROUND)
			ai.manoeuvre = MANOEUVRE_LOWALT;
		else if(2 * vel_ < 3 * classtype->minvel)
			ai.manoeuvre = MANOEUVRE_GAINSPEED;
		else
			ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;

		bool damagethem = false;
		bool damageus   = false;
		if(unf->classtype->aerobaticfactor == AEROBATIC_LOW)
		{
			if((Range < 100000) && (ai.manoeuvre == MANOEUVRE_TURNINGFIGHT))
			{
	  			FP reqval = 4500.0 * FP(Art_Int.CountSquadronSize(this)) * (256.0 + FP(ai.combatskill)) / (FP(Art_Int.CountSquadronSize(unf)) * (256.0 + FP(unf->ai.combatskill)));
				if(Math_Lib.rnd() < reqval)	
					damagethem = true;

				{
					FP reqval = 1500.0 * FP(Art_Int.CountSquadronSize(unf)) * (256.0 + FP(unf->ai.combatskill)) / (FP(Art_Int.CountSquadronSize(this)) * (256.0 + FP(ai.combatskill)));
					if(Math_Lib.rnd() < reqval)
						damageus = true;
				}
			}
		}
		else
		{
			FP acstrengthus	  = 0.75;
			FP acstrengththem = 0.75;
			switch(classtype->visible)
			{
				case SPIT:	acstrengthus = 1.00;	break;
				case HURR:	acstrengthus = 0.90;	break;
				case DEF:	acstrengthus = 0.60;	break;
				case ME109:	acstrengthus = 0.95;	break;
				case ME110:	acstrengthus = 0.85;	break;
				case JU87:	acstrengthus = 0.50;	break;
			}
			switch(unf->classtype->visible)
			{
				case SPIT:	acstrengththem = 1.00;	break;
				case HURR:	acstrengththem = 0.90;	break;
				case DEF:	acstrengththem = 0.60;	break;
				case ME109:	acstrengththem = 0.95;	break;
				case ME110:	acstrengththem = 0.85;	break;
				case JU87:	acstrengththem = 0.50;	break;
			}

			if((Range < 100000) && (ai.manoeuvre == MANOEUVRE_TURNINGFIGHT))
			{
	  			FP reqval = 4000.0 * acstrengthus * FP(Art_Int.CountSquadronSize(this)) * (256.0 + FP(ai.combatskill))
								/ (acstrengththem * FP(Art_Int.CountSquadronSize(unf)) * (256.0 + FP(unf->ai.combatskill)));
				if(Math_Lib.rnd() < reqval)	
					damagethem = true;
			}
		}

		bool gohome = false;

		if(damagethem)
		{
			UWord damage = 255;
			if(unf->IsUnexpandedSAG())
			{
				Fake_Damage.HitGroup(ai.unfriendly, ItemPtr(this), damage);
				if(!Art_Int.CountSquadronSize(unf))
					unf->DestroySag();
				if(unf->Status.deadtime)
					unf->DestroySag();
			}
			else
			{
				AirStrucPtr victim = Art_Int.FindTailie(unf);
				Fake_Damage.HitAircraft(victim, this, damage);
			}
		}

		if(damageus)
		{
 			Fake_Damage.HitGroup(ItemPtr(this), ai.unfriendly, 255);
			if(!Art_Int.CountSquadronSize(this))
			{
				DestroySag();
				return;
			}
		}

		if((ai.desiredrange > (10 * 60 * 100)) || (FuelShort(5 * 60 * 100)))
			gohome = true;

		if(gohome)
		{
			ai.ManStep = 0;
			manoeuvretime = 0;
			movecode = AUTOSAG_FOLLOWWP;
			information = IF_OUT_POS;
			SetUnfriendly(NULL);
			ai.manoeuvre = MANOEUVRE_SCREWYOUGUYSIMGOINGHOME;
			waypoint = waypoint->FindWP(WPNAME_EscDisperse);
		}

		SetManoeuvreTime(1500);
	}

	if(Range > COMBATRANGE)
		movecode = AUTO_PRECOMBAT;

}


void	SAGAirstruc::SAGDecisionCombat()
{
	if((!ai.unfriendly) || (AirStrucPtr(ai.unfriendly)->movecode == AUTOSAG_DESTROYED))
		movecode = AUTOSAG_FOLLOWWP;

	if (ai.LastAction()==wpengagetargetno)
	{

	}
	ai.LastAction()=wpacnoactionno;
}

void	SAGairgrp::SAGMovementCombat(int p,int s)
{
	if (target.Evaluate()<0||target.Evaluate()>IllegalBAND)	
		INT3;
	info_airgrpPtr a=Persons2::ConvertPtrUID(UniqueID(target.Evaluate()));
	if (a && Math_Lib.DistanceSquared(a->World.X-World.X,a->World.Y-World.Y,a->World.Z-World.Z)>METRES3000*METRES3000)
	{
		if (Todays_Packages[p].attackmethod>=Profile::AM_LWPACKS)
		{
			World.Z=a->World.Z-METRES2000+METRES100*(p%16);
			World.X=a->World.X+METRES2000-METRES200*(s%8);
			World.Y=a->World.Y;
		}
		else
		{
			World.Z=a->World.Z+METRES2000-METRES100*(p%16);
			World.X=a->World.X-METRES2000+METRES200*(s%8);
			World.Y=a->World.Y;
		}

		InterceptandRange(&a->World);
		if (!attitude.complex)
			attitude=new RotExpr;
		attitude[1]=HdgIntercept;
		attitude[2]=PitchIntercept;
		hdg=HdgIntercept;
	}
	position.MakeAbsWorldPos(World.Y);
	position[0][0]=World.X;
	position[0][2]=World.Z;
}
enum	{FIRSTKILLLEVEL=15,FIRSTSKILLDIFFMUL=1,STDKILLLEVEL=10,LOWKILLLEVEL=5};

static int CalcSkillDiff(info_airgrpPtr aa,int pa,int sa,info_airgrpPtr ad,int pd,int sd)
{
	float	skilldiff=
		2*(	Node_Data[Todays_Packages[pd][sd].squadnum].averageskill
				-	Node_Data[Todays_Packages[pa][sa].squadnum].averageskill	)	;
	skilldiff/=SKILL_STAGE;

	if (Todays_Packages[pd][sd].Squadron().AcType()>PT_ME110)
		skilldiff-=1;
	if (Todays_Packages[pd][sd].Squadron().AcType()==PT_ME110)
		skilldiff-=2;

	if (Todays_Packages[pa][sa].Squadron().AcType() > PT_ME110)
		skilldiff += 4;
	if (Todays_Packages[pa][sa].Squadron().AcType()==PT_ME110)
		skilldiff += 2;

	if (skilldiff < 0)
		skilldiff=skilldiff*2;

	int acdiff=Todays_Packages[pd][sd].numacleft-Todays_Packages[pa][sa].numacleft;
	skilldiff+=acdiff*0.5;

return skilldiff;

}

void	Profile::Squad::SendHome()
{
	submethod=SubMethod(submethod|SM_109RETURNING);
	info_airgrpPtr a=Persons2::ConvertPtrUID(instance);
	assert (a->wpref);
	a->movecode=AUTOSAG_FOLLOWWPHOME;
	a->target=ENABLE_COMPLEX_VAL;
	SetStatus(Profile::PS_OUTGOING);
	UniqueID currwp=a->wpref;
	while (currwp)
	{
		info_waypointPtr wp=Persons2::ConvertPtrUID(currwp);
		breakif (wp->wpact.Evaluate()==wpdisperseno);
		currwp=wp->NextWP(-1);
	}
	if (currwp)
		a->wpref=currwp;
	assert (a->wpref);
}

void	SAGairgrp::SAGDecisionCombat(int p,int s)
{

	Todays_Packages[p][s].fightperiods++;
	bool	forcetobreak=false;
	movecode=AUTOSAG_COMBATCIRCLES;
	bool	iftargetstopfightingforcegohome=false;
	bool	attackergohome=false;
	if (target.Evaluate()<0||target.Evaluate()>IllegalBAND)
		INT3;
	info_airgrpPtr a=Persons2::ConvertPtrUID(UniqueID(target.Evaluate()));
	if (ItemBase::OverFrance(World))
		forcetobreak=true;
	if (((p+s)&0x03)==((MMC.currtime/40)&0x03))
	{
		Coords3D p0,p1;
		p0=World;
		p1=Persons2::ConvertPtrUID(Todays_Packages[p][s].Squadron().homeairfield)->World;
		PlaneTypeSelect pt=Todays_Packages[p][s].Squadron().AcType();
		if (Todays_Packages[p].CalcFuel(&p0,&p1,pt,pt,0)+1000000>Todays_Packages[p][s].fuelleft) 
		{
			forcetobreak=true;attackergohome=true;
			Todays_Packages[p][s].submethod=Profile::SubMethod(Todays_Packages[p][s].submethod|Profile::SM_109RETURNING);
		}
	}
	if (a==NULL)
	{
			if (Todays_Packages[p].StopFighting(s,this,true))
			{
				Todays_Packages.ChangeMessagesUID(Todays_Packages[p][s].instance,UID_BIT14+((p)<<5)+Todays_Packages[p].GetRaidIndFromSquadEntry(s));
				Todays_Packages[p][s].ApplyFlyingLosses(Todays_Packages[p].squadlist.AcBitsSquad(s));
				if (Todays_Packages[p].squadlist.AllInStatus(Profile::PS_COMPLETE))
					Todays_Packages[p].PackageComplete();
			}
			return;

	}
	int tp,ts;
	Todays_Packages.GetACSquadEntry(UniqueID(target.Evaluate()),tp,ts);

	if (Todays_Packages[tp][ts].status>Profile::PS_ACTIVE_MAX)
	{
		if (Todays_Packages[p].StopFighting(s,this))
		{
			Todays_Packages.ChangeMessagesUID(Todays_Packages[p][s].instance,UID_BIT14+((p)<<5)+Todays_Packages[p].GetRaidIndFromSquadEntry(s));
			Todays_Packages[p][s].ApplyFlyingLosses(Todays_Packages[p].squadlist.AcBitsSquad(s));
			if (Todays_Packages[p].squadlist.AllInStatus(Profile::PS_COMPLETE))
				Todays_Packages[p].PackageComplete();
		}
		return;
	}

	if (a->target.Evaluate()==GOT_UNDEFINED_VAL || a->target.Evaluate()==0)
	{
		int	killthem=FIRSTKILLLEVEL;
		int	skilldiff=CalcSkillDiff(this,p,s,a,tp,ts);
		Todays_Packages[tp][ts].KillSome(killthem-skilldiff*FIRSTSKILLDIFFMUL,Todays_Packages[p][s]);

		if (	(Todays_Packages[tp][ts].method&Profile::AM_GROUPMASK)!=Profile::AM_LWPACKS
			||	Todays_Packages[tp][ts].method==Profile::AM_DECOYPATROL
			)
		{
			Coords3D p0,p1;
			p0=a->World;
			p1=Persons2::ConvertPtrUID(Todays_Packages[tp][ts].Squadron().homeairfield)->World;
			PlaneTypeSelect pt=Todays_Packages[tp][ts].Squadron().AcType();
			if (!(Todays_Packages[tp][ts].submethod&Profile::SM_109RETURNING))
				if (Todays_Packages[tp].CalcFuel(&p0,&p1,pt,pt,0)+1000000<Todays_Packages[tp][ts].fuelleft)
				{
					a->movecode=AUTOSAG_COMBAT;
					Todays_Packages[tp][ts].SetStatus(Profile::PS_ENEMYSIGHTED);

					a->target=Todays_Packages[p][s].instance;
					if (a->target.Evaluate()<0||a->target.Evaluate()>IllegalBAND)
						INT3;	
				}
				else
				{
					Todays_Packages[tp][ts].SendHome();
				}
		}
		else
		{
			iftargetstopfightingforcegohome=true;
			info_airgrpPtr ptr=NULL;
			int	defenderline=0;
			if (Math_Lib.rnd(3)==0)
				Todays_Packages[p][s].KillSome(1,Todays_Packages[tp][ts]);

			int re=Todays_Packages[tp].GetRaidIndFromSquadEntry(ts);
			int sqmin=Todays_Packages[tp].RaidNumEntriesMinSq(re);
			{
				int sqmax=Todays_Packages[tp].RaidNumEntriesMaxSq(re);
				UniqueID ouruid=Todays_Packages[p][s].instance;
				for (;sqmin<sqmax;sqmax--)
				{
						ptr=Persons2::ConvertPtrUID(Todays_Packages[tp][sqmax].instance);
						if (ptr && ptr->target.Evaluate()==ouruid)
						{
							defenderline=sqmax;
							break;
						}
				}

			}			
			if (defenderline)
			{
				if (ptr->movecode==AUTOSAG_COMBAT|| ptr->movecode==AUTOSAG_COMBATCIRCLES)
					if (Math_Lib.rnd(Todays_Packages[p][s].numacoriginal*3)>=Todays_Packages[p][s].numacleft)
						target=Todays_Packages[tp][defenderline].instance;
			}
			else
			{
				int sqmax=Todays_Packages[tp].RaidNumEntriesMaxSq(re);
				int	sparesq=-1,escortsq=-1;
				for (;sqmin<=sqmax;sqmax--)
					if (	Todays_Packages[tp][sqmax].method>=Profile::AM_DETACHED 
						&&	Todays_Packages[tp][sqmax].status<Profile::PS_ACTIVE_MAX
						&&	Todays_Packages[tp][sqmax].status>Profile::PS_TAKINGOFF
						&&	!(Todays_Packages[tp][sqmax].submethod&Profile::SM_109RETURNING)
						)
					{
						info_airgrpPtr p=Persons2::ConvertPtrUID(Todays_Packages[tp][sqmax].instance);
						if (p)
							if (p->target.Evaluate()==ENABLE_COMPLEX_VAL || p->target.Evaluate()==0)
							{
								if (Math_Lib.DistanceSquared(p->World.X-World.X,p->World.Z-World.Z)<METRES20KM*METRES20KM)
									if (Math_Lib.DistanceSquared(p->World.X-World.X,p->World.Z-World.Z)<METRES10KM*METRES10KM)
										if (p->leader.Evaluate()==Todays_Packages[tp][ts].instance
											&& (	Todays_Packages[tp][sqmax].method<=Profile::AM_RETURNESCORT 
												||	p->movecode!=AUTOSAG_FOLLOWWP
											)	)
											escortsq=sqmax;
										else
											sparesq=sqmax;
									else
										if (sparesq==-1)
											sparesq=sqmax;
							}
					}
				NOP;
				if (escortsq!=-1)
					sparesq=escortsq;
				if (sparesq==-1)
				{
					for (sqmin=0,sqmax=Todays_Packages[tp].squadlist-1;sqmin<=sqmax;sqmax--)
						if (	Todays_Packages[tp][sqmax].method>=Profile::AM_DETACHED 
 							&&	Todays_Packages[tp][sqmax].status<Profile::PS_TAKINGOFF
 							&&	Todays_Packages[tp][sqmax].status>Profile::PS_ACTIVE_MAX
							&&	!(Todays_Packages[tp][sqmax].submethod&Profile::SM_109RETURNING)
							)
						{
							info_airgrpPtr p=Persons2::ConvertPtrUID(Todays_Packages[tp][sqmax].instance);
							if (p && p->target.Evaluate()==ENABLE_COMPLEX_VAL)
								if (Math_Lib.DistanceSquared(p->World.X-World.X,p->World.Z-World.Z)<METRES10KM*METRES10KM)
									if (p->leader.Evaluate()==Todays_Packages[tp][ts].instance)
										escortsq=sqmax;
									else
										if (escortsq==-1 && Todays_Packages[tp][sqmax].method<Profile::AM_ATTACHED)
											escortsq=sqmax;
										else
											sparesq=sqmax;
								else
									if (sparesq==-1)
										sparesq=sqmax;
						}
					if (escortsq!=-1)
						sparesq=escortsq;
					escortsq=-1;
				}

				if (sparesq!=-1)
				{
					info_airgrpPtr ap=Persons2::ConvertPtrUID(Todays_Packages[tp][sparesq].instance);
					if (escortsq!=-1)
					{
						ap->movecode=AUTOSAG_COMBAT;
						Todays_Packages[tp][sparesq].SetStatus(Profile::PS_ENEMYSIGHTED);
					}
					else
					{
						ap->movecode=AUTOSAG_PRECOMBAT;
						Todays_Packages[tp][sparesq].SetStatus(Profile::PS_ENEMYSIGHTED);
					}

					ap->target=Todays_Packages[p][s].instance;
					if (ap->target.Evaluate()<0||ap->target.Evaluate()>IllegalBAND)	
						INT3;

				}
				else
					if (Todays_Packages[tp][ts].Squadron().AcType()==PT_JU87)
					{
						a->movecode=AUTOSAG_COMBAT;
						Todays_Packages[tp][ts].SetStatus(Profile::PS_ENEMYSIGHTED);
						a->target=Todays_Packages[p][s].instance;
 						UniqueID currwp=a->wpref;
						while (currwp)
						{
							info_waypointPtr wp=Persons2::ConvertPtrUID(currwp);
							breakif (wp->wpact.Evaluate()==wpdisperseno);
							currwp=wp->NextWP(ts);
						}
						if (currwp)
							a->wpref=currwp;
				    	assert (wpref);

						if (a->target.Evaluate()<0||a->target.Evaluate()>IllegalBAND)	
							INT3;

					}
			}
		}
	}
	else
	{
		if (a->target!=Todays_Packages[p][s].instance)
		{
			int currtrgsq;
#ifndef NDEBUG
			if (	!Todays_Packages[p].GetACSquadEntry(UniqueID(a->target.Evaluate()),currtrgsq)
				||	 (Todays_Packages[p][currtrgsq].method&Profile::AM_GROUPMASK)!=Profile::AM_LWPACKS
				)
				NOP;
#endif
			currtrgsq=Todays_Packages[p][s].instance;
			if (Math_Lib.rnd(Todays_Packages[p][s].numacoriginal*3)>=Todays_Packages[p][s].numacleft)
			{
				int sparesq=-1,escortsq=-1;
				int sharedleader=a->leader;
				UniqueID myinst;
				if (sharedleader==ENABLE_COMPLEX_VAL || sharedleader==0)
					sharedleader=-2;

				for (int sqmin=0,sqmax=Todays_Packages[tp].squadlist-1;sqmin<=sqmax;sqmax--)
					if (	Todays_Packages[tp][sqmax].method>=Profile::AM_DETACHED 
 						&&	Todays_Packages[tp][sqmax].status<Profile::PS_ACTIVE_MAX
						&&	Todays_Packages[tp][sqmax].status>Profile::PS_TAKINGOFF
						&&	!(Todays_Packages[tp][sqmax].submethod&Profile::SM_109RETURNING)
						)
					{
						myinst=Todays_Packages[tp][sqmax].instance;
						info_airgrpPtr p=Persons2::ConvertPtrUID(myinst);
							if (p)
								if (p->target.Evaluate()==ENABLE_COMPLEX_VAL)
								{
									if (Math_Lib.DistanceSquared(p->World.X-World.X,p->World.Z-World.Z)<METRES10KM*METRES10KM)
										if (	p->leader==Todays_Packages[tp][ts].instance
											||	p->leader==sharedleader
											||	myinst==sharedleader
											)
											escortsq=sqmax;
										else
											if (escortsq==-1 && Todays_Packages[tp][sqmax].method<Profile::AM_ATTACHED)
												escortsq=sqmax;
											else
												sparesq=sqmax;
									else
										if (sparesq==-1)
											sparesq=sqmax;
								}
								else
									if (p->target.Evaluate()==currtrgsq)
									{
										escortsq=-2;
										break;
									}
					}
				NOP;
				if (escortsq!=-1)	 sparesq=escortsq;
				if (sparesq!=-2)
					if (sparesq!=-1)
					{
						info_airgrpPtr ap=Persons2::ConvertPtrUID(Todays_Packages[tp][sparesq].instance);
						ap->movecode=AUTOSAG_PRECOMBAT;
						ap->target=currtrgsq;
						Todays_Packages[tp][sparesq].SetStatus(Profile::PS_ENEMYSIGHTED);
					}
					else
						a->target=Todays_Packages[p][s].instance;
			}
			else
			if (Math_Lib.rnd(Todays_Packages[p][s].numacoriginal*3)>=Todays_Packages[p][s].numacleft)
			{
				a->target=Todays_Packages[p][s].instance;
			}

		}

		int	killthem=STDKILLLEVEL;
		int	skilldiff=CalcSkillDiff(this,p,s,a,tp,ts);
		if(Todays_Packages[p][s].Squadron().AcType()!=PT_JU87)
			if (Todays_Packages[tp][ts].KillSome(killthem-skilldiff,Todays_Packages[p][s]))
				if (Todays_Packages[tp][ts].Squadron().AcType()==PT_JU87 && Math_Lib.rnd()>0x5000)
					forcetobreak=true;

	}

	if (Todays_Packages[p][s].numacleft<Todays_Packages[p][s].numacoriginal)
	{
		if (	Todays_Packages[p][s].numacleft<3
			||	Todays_Packages[p][s].numacleft*300+Todays_Packages[p][s].Squadron().averagemorale<Todays_Packages[p][s].numacoriginal*200
			)
			forcetobreak=true;

	}
	if (Todays_Packages[tp][ts].numacleft<Todays_Packages[tp][ts].numacoriginal)
		if (	Todays_Packages[tp][ts].numacleft<3
			||	Todays_Packages[tp][ts].numacleft*300+Todays_Packages[tp][ts].Squadron().averagemorale<Todays_Packages[tp][ts].numacoriginal*200
			)
			forcetobreak=true;

	if (Todays_Packages[p][s].fightperiods+Math_Lib.rnd(5)>20)
	{
		forcetobreak=true;
		attackergohome=true;
	}

	if (	forcetobreak	)
	{
		if (Todays_Packages[p].StopFighting(s,this,attackergohome))
		{
			Todays_Packages.ChangeMessagesUID(Todays_Packages[p][s].instance,UID_BIT14+((p)<<5)+Todays_Packages[p].GetRaidIndFromSquadEntry(s));
			Todays_Packages[p][s].ApplyFlyingLosses(Todays_Packages[p].squadlist.AcBitsSquad(s));
			if (Todays_Packages[p].squadlist.AllInStatus(Profile::PS_COMPLETE))
				Todays_Packages[p].PackageComplete();
		}		
		if (Todays_Packages[tp].StopFighting(ts,a,iftargetstopfightingforcegohome))
		{
			Todays_Packages.ChangeMessagesUID(Todays_Packages[tp][ts].instance,UID_BIT14+((tp)<<5)+Todays_Packages[tp].GetRaidIndFromSquadEntry(ts));
			Todays_Packages[tp][ts].ApplyFlyingLosses(Todays_Packages[tp].squadlist.AcBitsSquad(ts));
			if (Todays_Packages[tp].squadlist.AllInStatus(Profile::PS_COMPLETE))
				Todays_Packages[tp].PackageComplete();
		}
	}

}
bool	Profile::StopFighting(int sl,info_airgrpPtr a,bool forcegohome)
{
	Squad& squad=squadlist[sl];
	if (squad.numacleft==0)
	{
		if (squad.method>Profile::AM_LWPACKS)
		{
			Diary::RaidGroup* rg=Squad_Diary.GetRaidGroup(Squad_Diary.GetDiaryPtr(squad.diaryentry));
			if (rg->missresult>MR_LOSTAPPRTARG)
				rg->missresult=MR_LOSTLEAVETARG;
			else
				rg->missresult=MR_LOSTAPPRTARG;
		}

		a->movecode=AUTOSAG_DESTROYED;
		a->target=ENABLE_COMPLEX_VAL;
		SquadComplete(sl);

		return true;
	}
	elseif 	(	!forcegohome 
			&&	squad.numacleft*2>squad.numacoriginal	)
	{
		if (a->movecode==AUTOSAG_COMBAT || a->movecode==AUTOSAG_COMBATCIRCLES)
			if (squad.method<Profile::AM_LWPACKS)
			{
				a->movecode=AUTOSAG_PRECOMBAT;
				squad.SetStatus(Profile::PS_DETAILRAID);
			}
			else
			{
				UniqueID trg=UniqueID(a->target.Evaluate());
				int	p,sq;
				Todays_Packages.GetACSquadEntry(trg,p,sq);
				Diary::RaidGroup* rg=Squad_Diary.GetRaidGroup(Squad_Diary.GetDiaryPtr(squad.diaryentry));
				if (rg->missresult<=MR_ABORTEDTARG)
					if (Todays_Packages[p][sq].numacditched*2>squad.numacditched*3)
						if (Todays_Packages[p][sq].numacditched*3>squad.numacditched*2)
							rg->missresult=MR_ENGAGEDGOODRES;
						else
							rg->missresult=MR_ENGAGEDMEDRES;
					else
							rg->missresult=MR_ENGAGEDBADRES;
				if (	squadlist.AnyMainInStatus(Profile::PS_INCOMING)
					||	squadlist.AnyMainInStatus(Profile::PS_TARGETAREA) )
				{
					a->movecode=AUTOSAG_FOLLOWWP;
					squad.SetStatus(Profile::PS_INCOMING);
				}
				else
				{
					a->movecode=AUTOSAG_FOLLOWWPHOME;
					squad.SetStatus(Profile::PS_OUTGOING);
					UniqueID wpref=a->wpref;
		 			while (wpref)
					{
						info_waypointPtr wp=Persons2::ConvertPtrUID(wpref);
						int name=wp->uid.Evaluate();
						breakif (name==-SGR_WPP_EscDisperse || name==-SGR_WPP_BombDisperse);
						wpref=wp->NextWP(sl);
					}
					if (wpref)
						a->wpref=wpref;
					assert(a->wpref);
				}

				a->target=ENABLE_COMPLEX_VAL;

			}
		return false;
	}
	else
	{
		squad.SendHome();
		if (squad.method>Profile::AM_LWPACKS && squad.method<Profile::AM_ESCORTTYPES)
			if (Math_Lib.rnd()>RND50PC)
			{
				if (sl>=1 && squadlist[sl-1].squadnum==squad.squadnum)
					{
						squadlist[sl-1].SendHome();
						if (sl>=2 &&  squadlist[sl-2].squadnum==squad.squadnum)
						{
							squadlist[sl-2].SendHome();
							if (sl>=3 &&  squadlist[sl-3].squadnum==squad.squadnum)
								squadlist[sl-3].SendHome();
						}
					}
				int max=squadlist;
				if (sl+1<max && squadlist[sl+1].squadnum==squad.squadnum)
					{
						squadlist[sl+1].SendHome();
						if (sl+2<max &&  squadlist[sl+2].squadnum==squad.squadnum)
						{
							squadlist[sl+2].SendHome();
							if (sl+3<max &&  squadlist[sl+3].squadnum==squad.squadnum)
								squadlist[sl+3].SendHome();
						}
					}
			}


		if (squad.method>Profile::AM_LWPACKS)
		{
			Diary::RaidGroup* rg=Squad_Diary.GetRaidGroup(Squad_Diary.GetDiaryPtr(squad.diaryentry));
			if (rg->missresult<MR_ABORTEDTARG)
				rg->missresult=MR_ABORTEDTARG;
		}
		return false;
	}

}

int	Profile::Squad::KillSome(int howmanytokill,Profile::Squad& killer)
{
	assert ((method<AM_LWPACKS)!=(killer.method<AM_LWPACKS));
	enum	
	{
		PER_FR_FACTOR=130
	};
		enum	{	KILL_LOW=0x2000,KILL_MED=0x05000,KILL_HIGH=0x9000,
					KILL_LOSS=0xA000,KILL_PILOT=0xD000,KILL_LEADER=0xFF00};

	SquadronBase*	squaddiary=Squad_Diary.GetDiaryPtr(diaryentry);
	SquadronBase*	killersquaddiary=Squad_Diary.GetDiaryPtr(killer.diaryentry);

	static int rafenv=-2, lwenv=-2;
	if (rafenv==-2)
	{
		const char* e=getenv("BOB_RAF_HIT_PCT"); rafenv=(e && *e)?atoi(e):-1;
		e=getenv("BOB_LW_HIT_PCT"); lwenv=(e && *e)?atoi(e):-1;
	}
	int hitpct;
	{
		int cd=(int)MMC.currdate;
		int ph=(cd<(int)AUG12th1940+(int)SECSPERDAY)?0:((cd<(int)AUG24th1940)?1:((cd<(int)SEP7th1940)?2:((cd<(int)SEP1940+30*(int)SECSPERDAY)?3:4)));
		if (Squadron().squadron<SQ_LW_START)
		{
			static int t3=-1; if (t3<0) { const char* e=getenv("BOB_CAMP_TUNE3_OFF"); t3=(e && *e && *e!='0')?0:1; }
			static const int rafphase[2][5]={{25,42,170,300,100},{25,42,250,300,100}};
			hitpct=(rafenv>0)?rafenv:rafphase[t3][ph];
		}
		else
		{	static int t3=-1; if (t3<0) { const char* e=getenv("BOB_CAMP_TUNE3_OFF"); t3=(e && *e && *e!='0')?0:1; }
			static int t4=-1; if (t4<0) { const char* e=getenv("BOB_CAMP_TUNE4_OFF"); t4=(e && *e && *e!='0')?0:1; }
			static const int lwphase[3][5]={{70,200,130,130,90},{70,200,130,165,90},{70,200,130,190,104}};
			hitpct=(lwenv>0)?lwenv:lwphase[t3?(t4?2:1):0][ph];
		}
	}
	int frfactor=(PER_FR_FACTOR*100)/hitpct;
	int rndv=Math_Lib.rnd(frfactor);
	bool dokill=rndv<howmanytokill;
	{ static int tk=-1; if (tk<0) tk=getenv("BOB_TRACE_KILL")?1:0;
	  if (tk>0) { extern thread_local int bdg_in_sim; extern volatile int bdg_sim_started; fprintf(stderr,"[kill2] insim=%d started=%d rnd=%d frf=%d hitpct=%d cnt=%d bc=%d,%d tid=%lu\n",bdg_in_sim,(int)bdg_sim_started,rndv,frfactor,hitpct,(int)Math_Lib.GetRndCount(),(int)Math_Lib.Getbval(),(int)Math_Lib.Getcval(),(unsigned long)pthread_self()); }
	  if (tk) fprintf(stderr,"[kill] att=%s atype=%d vtype=%d k=%d hit=%d aleft=%d vleft=%d askill=%d vskill=%d\n",(killer.method<AM_LWPACKS)?"RAF":"LW",(int)killer.Squadron().AcType(),(int)Squadron().AcType(),howmanytokill,(int)dokill,(int)killer.numacleft,(int)numacleft,(int)killer.Squadron().averageskill,(int)Squadron().averageskill); }
	int rv=0;
	COMBATSHIFT=3;
	UByte buff[3]={'A'+instance-SagBAND,0,0};
	if (howmanytokill>15)
		buff[2]='+';
	if (howmanytokill>25)
		buff[2]='#';


	if (dokill)
	{
		howmanytokill=1;
		if (numacleft)
		for (int i=0;i<howmanytokill;i++)
		{

			int level=Math_Lib.rnd();
			if (level>KILL_LOSS)
			{	
				rv+=1;
				if (Math_Lib.rnd(numacleft)<numacrecoveredlow)
				{
					numacrecoveredlow--;
					assert(squaddiary->numacdamaged);
					squaddiary->numacdamaged--;
				}
				numacleft--;
				numacditched++;
				squaddiary->numlosses++;
				killersquaddiary->CreditClaim(Squadron().AcType(),1);
				Coords3D& w=Persons2::ConvertPtrUID(instance)->World;
				if (method>=AM_LWPACKS && !ItemBase::OverFrance(w))
					level+=(w.Z-w.X+METRES100KM)/METRES10;
					

				if (level>KILL_PILOT)
				{
					numpilotslost++;
					squaddiary->numpilotslost++;
					if (Squadron().AcType()>=PT_ME110)
						squaddiary->numpilotslost++;
					if (Squadron().AcType()>=PT_GER_NONFLY)
						squaddiary->numpilotslost+=3;

					if (level>KILL_LEADER)
					{
						squaddiary->leaderkilled=LK_1ST;
						leaderlost=true;
					}
				}

			}
			else
				if (level>KILL_LOW)
				{
					if (level>KILL_MED)
					{
						if (Math_Lib.rnd(numacleft)<numacrecoveredlow)
							numacrecoveredlow--;
						else
							squaddiary->numacdamaged++;
						numacleft--;
						numacditched++;
						if (level>KILL_HIGH)
							numacrecoveredbad++;
						else
							numacrecoveredmed++;
						killersquaddiary->CreditClaim(Squadron().AcType(),1);
					}
					else
						if ((numacleft-numacrecoveredlow)>0)
						{
							numacrecoveredlow++;
							squaddiary->numacdamaged++;
						}
				}
				else
					buff[0]+=32;


		}

	}
	else
		buff[0]+=32;
	if (howmanytokill<7 || howmanytokill>15)
		Mono_Text.PrintAt(DEBUGCOLUMN+1,killer.instance-SagBAND,buff);
	else
		Mono_Text.PrintAt(DEBUGCOLUMN+2,killer.instance-SagBAND,buff);
	return rv;
}
void	SAGAirstruc::SAGMovementCombatCircles()
{
	movecode = AUTOSAG_COMBAT;
	SAGMovementCombat();
}


void	SAGairgrp::SAGMovementCombatCircles(int p,int s)
{
}

void	SAGAirstruc::SAGDecisionCombatCircles()
{
}

void	SAGairgrp::SAGDecisionCombatCircles(int p,int s)
{
		movecode=AUTOSAG_COMBAT;

}
void	SAGAirstruc::SAGMovementPostCombat()
{
	movecode = AUTOSAG_FOLLOWWP;
	SAGMovementFollowWP();

	if(PatchAppropriate())
		PatchGroupAndAnim();	
	
	int DoNothingForABreakpoint = 0;
}

void	SAGairgrp::SAGMovementPostCombat(int p,int s)
{
}
void	SAGAirstruc::SAGDecisionPostCombat()
{
}

void	SAGairgrp::SAGDecisionPostCombat(int p,int s)
{
}
void	SAGAirstruc::SAGMovementBombingApproach()
{
	movecode = AUTOSAG_FOLLOWWP;
	ai.unfriendly = NULL;

	if(PatchAppropriate())
		PatchGroupAndAnim();	
	
	Move().AutoFollowWp();
}


void	SAGairgrp::SAGMovementBombingApproach(int p,int s)
{
	info_airgrp* escortee=GetValidEscortee(p,s);
	if (!escortee)
		if (Todays_Packages[p][s].Squadron().AcType()<=PT_JU87)
			CruiseToWp(SECSPERSAGFRAME/2,false,true);
		else
			CruiseToWp(SECSPERSAGFRAME,false,true);
	else
		FlyAsEscort(escortee,p,s);

}
void	SAGAirstruc::SAGDecisionBombingApproach()
{
}

void	SAGairgrp::SAGDecisionBombingApproach(int p,int s)
{
	int travel;
	info_waypoint* wp;
	WaypointOffsetSub wos;								
	if (!GetCruiseToWp(5,false,true,	travel,wp,wos))								
		movecode=AUTOSAG_BOMB;
}
void	SAGAirstruc::SAGMovementBombing()
{
	if(PatchAppropriate())
		PatchGroupAndAnim();	
	
	Move().AutoBomb();
}


void	SAGairgrp::SAGMovementBombing(int p,int s)
{
	info_waypointPtr wp=Persons2::ConvertPtrUID(wpref);

}
void	SAGAirstruc::SAGDecisionBombing()
{
}

void	SAGairgrp::SAGDecisionBombing(int p,int s)
{
	Todays_Packages[p][s].SetStatus(Profile::PS_OUTGOING);
	Diary::RaidGroup* rg=Squad_Diary.GetRaidGroup(Squad_Diary.GetDiaryPtr(Todays_Packages[p][s].diaryentry));	
	if (Todays_Packages[p][s].method==Profile::AM_RECON)
	{
		rg->missresult=MR_RECONCOMPLETED;
	}
	else
		if (	MMC.Sky.Press0+(Todays_Packages[p][s].Squadron().averageskill/3)<1010
			&&	World.Y>METRES2000	)
		{
			rg->missresult=MR_ABORTEDTARG;
			Node_Data.intel.AddMessage(IntelMsg::HIGH_SPOTTING_LW,AS_TARG,SCRIPT_RAIDFAILHITTARGET ,Todays_Packages[p][s].instance,Todays_Packages[p].SquadTarget(s),TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p].CountRaid(s)));
			Node_Data.intel.AddMessage(IntelMsg::HIGH_SPOTTING_WOMAN,AS_TARG,SCRIPT_RAIDTURNEDAWAY ,Todays_Packages[p][s].instance,Todays_Packages[p].SquadTarget(s),TargetIndexes(Todays_Packages[p][s].squadnum,Todays_Packages[p].CountRaid(s)));
		}
		else
		{
			int newlevel=0;
			if (Todays_Packages[p][s].method<Profile::AM_ESCORTTYPES)
			{
				if (Todays_Packages[p].squadlist.AnyMainInStatus(Profile::PS_TARGETAREA))
					newlevel=FakeDamage(Todays_Packages[p].SquadTarget(s),Todays_Packages[p][s].numacleft,Todays_Packages[p][s].Squadron().AcType(),UID_NULL);
				else
					newlevel=FakeDamage(Todays_Packages[p].SquadTarget(s),Todays_Packages[p][s].numacleft,Todays_Packages[p][s].Squadron().AcType(),Todays_Packages[p][s].instance);
				if (newlevel<Target::TS_LIGHTDAMAGE)
					rg->missresult=MR_ATTACKNODAMAGE;
				else 
					if (newlevel<Target::TS_BADDAMAGE)
						rg->missresult=MR_ATTACKSLIGHTDAMAGE;
					else
						rg->missresult=MR_ATTACKSUCCESS;
			}
		}
	movecode=AUTOSAG_FOLLOWWPHOME;
}

void	SAGAirstruc::SAGMovementDeathGlide()
{
	if(PatchAppropriate())
		PatchGroupAndAnim();	
	
	Move().AutoDeathGlide();
}

void	SAGAirstruc::SAGMovementTrackExpanded()
{
	AirStrucPtr	xl=fly.expandedsag;
	assert(xl);
	World=xl->World;
	roll=xl->roll;
	hdg=xl->hdg;
	pitch=xl->pitch;
	waypoint=xl->waypoint;

	vel_ = xl->vel_;
	vel_x = xl->vel_x;
	vel_y = xl->vel_y;
	vel_z = xl->vel_z;
	ai.ManStep <<= xl->ai.ManStep;
	ai.manoeuvre <<= xl->ai.manoeuvre;
	information = xl->information;
	if(xl->ai.unfriendly)
	{
		if(xl->ai.unfriendly->Status.size == AIRSTRUCSIZE)
		{
			AirStrucPtr unf = AirStrucPtr(xl->ai.unfriendly);
			if((unf->fly.expandedsag) && (!unf->fly.numinsag))
			{
				if(ai.unfriendly != unf->fly.expandedsag)
					SetUnfriendly(unf->fly.expandedsag);
			}
			else if(ai.unfriendly != unf)
				SetUnfriendly(unf);
			if((xl->movecode == AUTO_COMBAT) || (xl->movecode == AUTO_PRECOMBAT))
				movecode = AUTOSAG_TRACKEXPCOMBAT;
		}
		else
			ai.unfriendly = xl->ai.unfriendly;
	}
	else
		if(		(xl->movecode != AUTO_COMBAT)
			&&	(xl->movecode != AUTO_PRECOMBAT)	)
		{
			movecode = AUTOSAG_TRACKEXPFOLLOW;
			if((ai.unfriendly) && (xl->movecode != AUTO_BOMB))
			{
				if((ai.unfriendly->Status.size == AIRSTRUCSIZE) && (AirStrucPtr(ai.unfriendly)->ai.attacker == this))
					AirStrucPtr(ai.unfriendly)->ai.attacker = NULL;
				ai.unfriendly = NULL;
			}
		}

	uniqueID.changed = TRUE;
}


void	SAGairgrp::SAGMovementTrackExpanded(int p,int s)
{
}


void	SAGAirstruc::SAGDecisionTrackExpanded()
{
	if(fly.expandedsag->PlayerInGroup())
		return;

	PlaneTypeSelect actype = MergeTypes(classtype->planetext);
	if(classtype->planetext > PT_GER_NONFLY)
		actype = PT_GER_NONFLY;
	FP Range2 = Distance3DSquared(&Persons2::PlayerGhostAC->World);
	if(Range2 < FP(2 * VISIBLERANGE) * FP(2 * VISIBLERANGE))
	{
		for(AirStrucPtr ld = fly.expandedsag; ld; ld = ld->fly.nextflight)
			for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
			{
				FP range2 = ac->Distance3DSquared(&Persons2::PlayerGhostAC->World);
				if(range2 < Range2)
					Range2 = range2;
			}

		FP TriggerRange2 = Persons3::sagexpcounts[actype].currenttriggerrange;
		TriggerRange2 *= TriggerRange2;
		if((movecode == AUTOSAG_TRACKEXPCOMBAT)	|| (ai.attacker))
			Range2 *= (1.0 / (4.0 * 4.0));
																														
		if(Range2 > TriggerRange2)
		{
			if(Range2 > 4 * TriggerRange2)
				ContractSag(false);
			else
			{
				bool inform = true;
				for(AirStrucPtr l = fly.expandedsag; l; l = l->fly.nextflight)
					for(AirStrucPtr w = l; w; w = w->Follower())
						if(!w->information)
							inform = false;
				if(inform)
					ContractSag(false);	
			}
		}
	}
	else
		ContractSag(false);

	assert((movecode&-2)!=AUTOSAG_TRACKEXPFOLLOW || fly.expandedsag);
}

void	SAGairgrp::SAGDecisionTrackExpanded(int p,int s)
{
}

void	SAGAirstruc::SAGMovementTrackExpandedCombat()
{
	SAGMovementTrackExpanded();
}


void	SAGairgrp::SAGMovementTrackExpandedCombat(int p,int s)
{
}


void	SAGAirstruc::SAGDecisionTrackExpandedCombat()
{	
	SAGDecisionTrackExpanded();
}


void	SAGairgrp::SAGDecisionTrackExpandedCombat(int p,int s)
{
}
void	SAGAirstruc::SAGMovementDestroyed()
{

}
void	SAGairgrp::SAGMovementDestroyed(int p,int s)
{
}
void	SAGAirstruc::SAGDecisionDestroyed()
{
}
void	SAGairgrp::SAGDecisionDestroyed(int p,int s)
{
}

void AirStruc::DestroySag()
{
	
	if((fly.expandedsag) && (!fly.expandedsag->Status.deadtime))
		INT3;

	int num = Art_Int.CountSquadronSize(this);
	if(num > 1)
		INT3;

	SAGDeathSequenceOverride(AUTOSAG_DESTROYED);

	animptr	adptr = Anim;
	GroupItterator gi(shape,Anim);
	while(gi)
	{
		Squad_Diary.SetAC(this,adptr);

		gi.AnimDataMAD().IsInvisible = 1;
		gi.AnimDataMAD().itemstate = DEAD;

		adptr += SHAPE.GetElementAnimOffset(ShapeNum(gi.GetGroupElt()->shapenum));

		gi++;

		Squad_Diary.UpdateACDamage();
	}

	DoAllSAGChecks();
}

Bool AirStruc::SAGDeathSequenceOverride(AutoMoveCodeTypeSelect newmovecode)
{
	SAGBreakForm();

	movecode = newmovecode;
	Status.deadtime = 1;

	return(TRUE);
}

void AirStruc::RecycleAC()
{
	if(fly.numinsag)
		INT3;

	if(movecode == AUTO_SPAREAC)
		return;
	
	if(		(leader) || (follower) || (ai.unfriendly) || (ai.attacker)
		||	(fly.leadflight) || (fly.nextflight) || (fly.expandedsag)	)
		BreakForm();
	
	if(currworld->vp->trackeditem2 == this)
		currworld->vp->trackeditem2 = NULL;

	PlaneTypeSelect actype = classtype->planetext;
	if(actype > PT_GER_NONFLY)
		actype = PT_GER_NONFLY;
	Persons3::sagexpcounts[actype].numactive--;
	Persons3::SagExpansionCounter::totalexpanded--;
	movecode = AUTO_SPAREAC;
	MinAnimData* animdata = (MinAnimData*)Anim;
	animdata->IsInvisible = 1;
	animdata->itemstate = DEAD;
	SHAPE.DetatchAllVapourStreams(this);

	currworld->RemoveFromWorld(this);
	World.X = 0;
	World.Y = 0;
	World.Z = 0;
	currworld->AddToWorld(this);
	uniqueID.changed = FALSE;
#ifdef _OLDWORLD
	OldWorld = World;
	OldSector = currworld->GetSector(this);
#endif
	DoAllSAGChecks();

	_Miles.StopItemSamples(this);

	if (this->fly.pModel)
		this->fly.pModel->CrashTime = 0;
}

bool SAGAirstruc::PatchAppropriate()
{
	if(Distance3DSquared(&Persons2::PlayerGhostAC->World) > FP(VISIBLERANGE) * FP(VISIBLERANGE) * 3.0)
		return(false);
		
	bool retval = false;

	switch(movecode)
	{
		case AUTOSAG_WAITTAKEOFF:
		case AUTOSAG_REFUELLING:
		case AUTOSAG_TRACKEXPFOLLOW:
		case AUTOSAG_TRACKEXPCOMBAT:
		case AUTOSAG_DESTROYED:
		case AUTOSAG_LAST:
			if((timeofday & 2047) == 0)
				retval = true;
			break;
			
		case AUTOSAG_TAKEOFF:
		case AUTOSAG_FOLLOWWP:
		case AUTOSAG_FOLLOWWPHOME:
		case AUTOSAG_LANDING:
		case AUTOSAG_PRECOMBAT:	
		case AUTOSAG_COMBAT:	
		case AUTOSAG_COMBATCIRCLES:
		case AUTOSAG_POSTCOMBAT:
		case AUTOSAG_BOMBAPPROACH:
		case AUTOSAG_BOMB:
		case AUTOSAG_DEATHGLIDE:
			if(SWord(roll) == 0)
			{
				if(Distance3DSquared(&Persons2::PlayerGhostAC->World) < FP(VISIBLERANGE) * FP(VISIBLERANGE) * (1.0 / 4.0))
				{
					if((timeofday & 127) == 0)
						retval = true;
				}
				else
					if((timeofday & 1023) == 0)
						retval = true;
				break;
			}
			else
				if(Distance3DSquared(&Persons2::PlayerGhostAC->World) < FP(VISIBLERANGE) * FP(VISIBLERANGE) * (1.0 / 4.0))
					retval = true;
				else
					if((timeofday & 31) == 0)
						retval = true;
	}
	return(retval);
}

void	AirStruc::PatchGroupAndAnim(ShapeNum newshape,int numactoenable)
{	
	{
		fly.numinsag=numactoenable;

		GroupItterator(shape).GetGroupElt()->shapenum=newshape;
		SHAPE.SetAnimData(this);
		for (GroupItterator gi(shape,Anim);gi++;)
		{
			gi.GetGroupElt()->shapenum=newshape;
			if (numactoenable-->0)
				gi.AnimDataMAD().IsInvisible=0;
			else
				gi.AnimDataMAD().IsInvisible=1;
		}

	}
	PatchGroupAndAnim();
}

void	AirStruc::PatchGroupAndAnim(FormationTypeIndex formation)
{
	SingleFormation	
		wingmanpos=Aircraft_Formations[(formation&FORMTYPE_WING)>>FORMTYPE_WING_SH],
		leaderpos=Squadron_Formations[(formation&(FORMTYPE_WING+FORMTYPE_SQUAD))>>FORMTYPE_WING_SH];
	PatchGroupAndAnim(wingmanpos,leaderpos);
}
void	AirStruc::PatchGroupAndAnim(SingleFormation wingmanpos,SingleFormation leaderpos)
{

	int totalac=fly.numinsag;
	int perfl=wingmanpos->GetPerFl(totalac);
	PatchGroupAndAnim(wingmanpos,leaderpos,perfl);
}

void	AirStruc::PatchGroupAndAnim(SingleFormation wingmanpos,SingleFormation leaderpos,int perfl)
{
	ShapeDescPtr sdptr = SHAPESTUFF.GetShapePtr(shape);
	UniqueID shapeuid = UniqueID(sdptr->InteractiveOffset);
	if((shapeuid) && (shapeuid != uniqueID.count) && (shapeuid >= SagBAND) && (shapeuid < SagBANDEND))
	{
		AirStrucPtr setter = AirStrucPtr(Persons2::ConvertPtrUID(shapeuid));
		if(		(!setter)	
			||	(setter->shape != shape)
			||	(setter->fly.expandedsag)
			||	((setter->movecode != AUTO_FOLLOWWP) && (movecode == AUTO_FOLLOWWP))
			)
			sdptr->InteractiveOffset = uniqueID.count;
		else
			return;
	}
	else
		sdptr->InteractiveOffset = uniqueID.count;

#if defined(BOB_LINUX)
	if (bob_afg_on() && leaderpos == &TakeOff_FormationSquad.formationtype && classtype)
	{
		const int pt = classtype->planetext;
		const SLong lat = bob_afg_lat_cm(pt), row = bob_afg_row_cm(pt);
		Float s, c; Math_Lib.high_sin_cos(hdg, s, c);
		if (perfl < 1) perfl = 1;
		COORDS3D box = {0,0,0}; int far_ = 0;
		GroupItterator gi(shape,Anim);
		gi.AnimDataMAD().IsInvisible=1;
		int eltsize=SHAPESTUFF.GetShapePtr(gi.shape)->Size;
		gi++;
		for (int m = 0; m < fly.numinsag; m++, gi++)
		{
			SLong right = (m % perfl) * lat, back = (m / perfl) * row;
			DOGROUP_PTR grpelt = gi.GetGroupElt();
			grpelt->xoffset = SLong(Float(right) * c - Float(back) * s);
			grpelt->yoffset = 0;
			grpelt->zoffset = SLong(-Float(right) * s - Float(back) * c);
			if (abs(grpelt->xoffset) > box.X) box.X = abs(grpelt->xoffset);
			if (abs(grpelt->zoffset) > box.Z) box.Z = abs(grpelt->zoffset);
			int r = int(right + back); if (r > far_) far_ = r;
		}
		sdptr->sx = (box.X >> 4) + eltsize; sdptr->sy = eltsize; sdptr->sz = (box.Z >> 4) + eltsize;
		sdptr->Size = (far_ >> 4) + eltsize;
		return;
	}
#endif
	int totalac=fly.numinsag;
	COORDS3D boxsize={0,0,0};int highestrange=0;

	int wingnum=0,flightnum=0;
	ANGLES h;
	Float sh,ch;
	GroupItterator gi(shape,Anim);
	gi.AnimDataMAD().IsInvisible=1;
	int eltsize=SHAPESTUFF.GetShapePtr(gi.shape)->Size;
	gi++;
	while (totalac--)
	{
		Coords3D	totaloffset={0,0,0};
		int	totalrange=0;
			if (wingnum)
			{
				totalrange=wingmanpos->wingpos[wingnum-1].range;
				h=hdg+wingmanpos->wingpos[wingnum-1].bearing;
				Math_Lib.high_sin_cos(h,sh,ch);
				totaloffset.X+=totalrange*sh;
				totaloffset.Z+=totalrange*ch;
				totaloffset.Y+=wingmanpos->wingpos[wingnum-1].delta_alt;
			}
			if (flightnum)
			{
				int range2=leaderpos->wingpos[flightnum-1].range;
				totalrange+=range2;
				h=hdg+leaderpos->wingpos[flightnum-1].bearing;
				Math_Lib.high_sin_cos(h,sh,ch);
				totaloffset.X+=range2*sh;
				totaloffset.Z+=range2*ch;
				totaloffset.Y+=leaderpos->wingpos[flightnum-1].delta_alt;
			}
		DOGROUP_PTR	grpelt=gi.GetGroupElt();
		grpelt->xoffset=totaloffset.X;
		grpelt->yoffset=totaloffset.Y;
		grpelt->zoffset=totaloffset.Z;

		if (totaloffset.X>boxsize.X)
			boxsize.X=totaloffset.X;
		elseif (-totaloffset.X>boxsize.X)
			boxsize.X=-totaloffset.X;
		if (totaloffset.Y>boxsize.Y)
			boxsize.Y=totaloffset.Y;
		elseif (-totaloffset.Y>boxsize.Y)
			boxsize.Y=-totaloffset.Y;
		if (totaloffset.Z>boxsize.Z)
			boxsize.Z=totaloffset.Z;
		elseif (-totaloffset.Z>boxsize.Z)
			boxsize.Z=-totaloffset.Z;
		if (totalrange>highestrange)
			highestrange+=totalrange;

		gi++;
		wingnum+=1;
		if (wingnum==perfl)
		{
			wingnum=0;
			flightnum++;
		}

	}
	sdptr->sx=(boxsize.X>>4)+eltsize;
	sdptr->sy=(boxsize.Y>>4)+eltsize;
	sdptr->sz=(boxsize.Z>>4)+eltsize;
	sdptr->Size=((highestrange+boxsize.Y)>>4)+eltsize;


}
void	AirStruc::ContractSag(bool forcedcontract)
{
	
	DoSAGChecks();
	DoAllSAGChecks();
#ifndef NDEBUG
	int sagsize = Art_Int.CountSquadronSize(this);
#endif

	MobileItemPtr thissag = MobileItemPtr(this);
	for(AirStrucPtr thislead = fly.expandedsag; thislead; thislead = thislead->fly.nextflight)
		for(AirStrucPtr thisfoll = thislead; thisfoll; thisfoll = thisfoll->Follower())
			for(int i = 0; i < ArtInt::ACARRAYSIZE; i++)
				if((ArtInt::ACArray[i]) && (ArtInt::ACArray[i] != this))
				{
					AirStrucPtr sag = ArtInt::ACArray[i]; 
					MobileItemPtr acmob = MobileItemPtr(thisfoll);
					if(sag->ai.unfriendly  == acmob)	INT3;
					if(sag->ai.attacker    == thisfoll)	INT3;
					if(sag->fly.leadflight == thisfoll)	sag->fly.leadflight= this;
					if(sag->fly.nextflight == thisfoll)	sag->fly.nextflight= this;
					
					for(AirStrucPtr lac = sag->fly.expandedsag; lac; lac = lac->fly.nextflight)
						for(AirStrucPtr fac = lac; fac; fac = fac->Follower())
						{
							if(fac->ai.unfriendly  == acmob)	fac->ai.unfriendly = thissag;
							if(fac->ai.attacker    == thisfoll)
							{
								fac->ai.attacker   = NULL;
								if((ai.unfriendly == sag) && (!sag->ai.attacker))
									sag->ai.attacker = this;
							}
							if(fac->fly.leadflight == thisfoll)	fac->fly.leadflight= this;
							if(fac->fly.nextflight == thisfoll)	fac->fly.nextflight= this;
						}
				}

	sentcontracted=FALSE;

	SingleFormation	wingmanpos=Aircraft_Formations[(formation&FORMTYPE_WING)>>FORMTYPE_WING_SH];
	int totalac=fly.numinsag;
	int perfl=wingmanpos->GetPerFl(totalac);
	PlaneTypeSelect actype=classtype->planetext;
	if (actype>PT_GER_NONFLY)
		actype=PT_GER_NONFLY;
	ClassPtr	classtype=this->classtype;
	Persons3::SagExpansionCounter* secp=&Persons3::sagexpcounts[actype];

	AutoMoveCodeTypeSelect separatemovecode = AUTOSAG_FOLLOWWP;

	switch (fly.expandedsag->movecode)
	{
		case	AUTO_WAIT4TIME	:		separatemovecode=AUTOSAG_WAITTAKEOFF;	break;
		case	AUTO_TAKEOFF	:		separatemovecode=AUTOSAG_TAKEOFF;	break;
		case	AUTO_FOLLOWWP	:		separatemovecode=AUTOSAG_FOLLOWWP;	break;
		case	AUTO_LANDING	:		separatemovecode=AUTOSAG_LANDING;	break;
		case	AUTO_PRECOMBAT	:		separatemovecode=AUTOSAG_PRECOMBAT;	break;
		case	AUTO_COMBAT	:			separatemovecode=AUTOSAG_COMBAT;	break;
		case	AUTO_BOMB	:	separatemovecode=AUTOSAG_BOMBAPPROACH;	break;
		case	AUTO_DEATHGLIDE	:	separatemovecode = AUTOSAG_DEATHGLIDE;	break;
		default:
		case		AUTOSAG_TRACKEXPFOLLOW:	
		case		AUTOSAG_TRACKEXPCOMBAT:	
		case		AUTOSAG_DESTROYED:		
		case		AUTOSAG_LAST:			INT3;	break;
	}
	movecode=separatemovecode;
	if((movecode == AUTOSAG_PRECOMBAT) || (movecode == AUTOSAG_COMBAT))
		if(!ai.unfriendly)
			movecode = AUTOSAG_FOLLOWWP;

	ai.manoeuvre <<= fly.expandedsag->ai.manoeuvre;
	ai.ManStep   <<= fly.expandedsag->ai.ManStep;
	manoeuvretime = fly.expandedsag->manoeuvretime;
	information = fly.expandedsag->information;
	Status = fly.expandedsag->Status;

	for(SWord i = 0; i < 4; i++)
		fly.fuel_content[i] = fly.expandedsag->fly.fuel_content[i];

	GroupItterator gi(shape,Anim);
	gi++;

	int flnum = 0;
	int acnum = 0;

	for (AirStrucPtr l=fly.expandedsag,l2;l;l=l2)
	{
		while(l->formpos != acnum + flnum)
		{
			gi++;
			acnum += 0x10;
			if(acnum >= perfl * 0x10)
			{
				flnum += 0x01;
				acnum = 0;
			}
		}

		l2=l->fly.nextflight;
		for (AirStrucPtr w=l,w2;w;w=w2)
		{
			while(w->formpos != acnum + flnum)
			{
				gi++;
				acnum += 0x10;
				if(acnum >= perfl * 0x10)
				{
					flnum += 0x01;
					acnum = 0;
				}
			}
			
			w2=w->Follower();
			gi.AnimDataMAD().IsInvisible = 0;
			animptr _gad = gi.GetAnimData();
			SHAPE.ACtoSAG(w, _gad);

			secp->numactive--;

			SHAPE.DetatchAllVapourStreams(w);

			w->currworld->RemoveFromWorld(w);
			Persons3::Reset3dAC(w,classtype->planetext);
			w->currworld->AddToWorld(w);

			Persons3::SagExpansionCounter::totalexpanded--;
			
#ifdef _OLDWORLD
			w->OldWorld = w->World;
			w->OldSector = w->currworld->GetSector(w);
#endif
			MinAnimData* animdata = (MinAnimData*)w->Anim;
			animdata->IsInvisible = 1;
			animdata->itemstate = DEAD;

			if(currworld->vp->trackeditem2 == w)
				currworld->vp->trackeditem2 = this;

			gi++;
			acnum += 0x10;
			if(acnum >= perfl * 0x10)
			{
				flnum += 0x01;
				acnum = 0;
			}
		}
	}
	Persons3::sagexpcounts[actype].SAGsexpanded--;
	fly.expandedsag = NULL;
	PatchGroupAndAnim();

#ifndef NDEBUG
	if(sagsize != Art_Int.CountSquadronSize(this))
		INT3;
#endif
	DoSAGChecks();
	DoAllSAGChecks();
}

AirStrucPtr	AirStruc::ExpandSag(bool forcedexpand)
{

	DoSAGChecks();
	DoAllSAGChecks();
#ifndef NDEBUG
	int sagsize = Art_Int.CountSquadronSize(this);
#endif

	sentexpanded=FALSE;
	PlaneTypeSelect actype=MergeTypes(classtype->planetext);
	if (Persons3::sagexpcounts[actype].numavailable-Persons3::sagexpcounts[actype].numactive>=fly.numinsag)
	{
		Persons3::sagexpcounts[actype].SAGsexpanded++;
		int wingnum=0, flightnum=0,
			groupnum=fly.originalformpos&InFormMAX;
		SingleFormation	
			wingmanpos=Aircraft_Formations[(formation&FORMTYPE_WING)>>FORMTYPE_WING_SH];
		int totalac=fly.numinsag;
		int perfl=wingmanpos->GetPerFl(totalac);
		int	lettering=ai.Lettering();
		if (fly.leadflight)
		{
			AirStrucPtr grplead=fly.leadflight;
			if (grplead->fly.numinsag==0)
				grplead=grplead->fly.expandedsag;
			
		}

		AutoMoveCodeTypeSelect separatemovecode=AUTO_FOLLOWWP;
		switch (movecode)
		{
			case	AUTOSAG_WAITTAKEOFF:	separatemovecode=AUTO_WAIT4TIME;	break;	
			case	AUTOSAG_TAKEOFF:		separatemovecode=AUTO_TAKEOFF;	break;
			case	AUTOSAG_FOLLOWWP:		separatemovecode=AUTO_FOLLOWWP;	break;
			case	AUTOSAG_FOLLOWWPHOME:	separatemovecode=AUTO_FOLLOWWP;	break;
			case	AUTOSAG_LANDING:		separatemovecode=AUTO_LANDING;	break;
			case	AUTOSAG_REFUELLING:		separatemovecode=AUTO_LANDING;	break;
			case	AUTOSAG_PRECOMBAT:		separatemovecode=AUTO_PRECOMBAT;	break;
			case	AUTOSAG_COMBAT:			separatemovecode=AUTO_COMBAT;	break;
			case	AUTOSAG_COMBATCIRCLES:	separatemovecode=AUTO_COMBAT;	break;
			case	AUTOSAG_POSTCOMBAT:		separatemovecode=AUTO_COMBAT;	break;
			case	AUTOSAG_BOMBAPPROACH:	separatemovecode=AUTO_BOMB;	break;
			case	AUTOSAG_BOMB:			separatemovecode=AUTO_BOMB;	break;
			case	AUTOSAG_DEATHGLIDE:		separatemovecode = AUTO_DEATHGLIDE;	break;
			case	AUTOSAG_TRACKEXPFOLLOW:	
			case	AUTOSAG_TRACKEXPCOMBAT:	
			case	AUTOSAG_DESTROYED:		
			case	AUTOSAG_LAST:			INT3;	break;
		}
		
		switch (movecode)
		{
			case	AUTOSAG_WAITTAKEOFF:		
			case	AUTOSAG_TAKEOFF:		
			case	AUTOSAG_FOLLOWWP:		
			case	AUTOSAG_FOLLOWWPHOME:	
			case	AUTOSAG_LANDING:		movecode=AUTOSAG_TRACKEXPFOLLOW;	break;
			case	AUTOSAG_REFUELLING:		movecode=AUTOSAG_TRACKEXPFOLLOW;	break;
			case	AUTOSAG_PRECOMBAT:		
			case	AUTOSAG_COMBAT:			
			case	AUTOSAG_COMBATCIRCLES:	
			case	AUTOSAG_POSTCOMBAT:		movecode=AUTOSAG_TRACKEXPCOMBAT;	break;
			case	AUTOSAG_BOMBAPPROACH:	
			case	AUTOSAG_BOMB:			movecode=AUTOSAG_TRACKEXPFOLLOW;	break;
			case	AUTOSAG_DEATHGLIDE:		movecode=AUTOSAG_TRACKEXPFOLLOW;	break;
			case	AUTOSAG_TRACKEXPFOLLOW:	
			case	AUTOSAG_TRACKEXPCOMBAT:	
			case	AUTOSAG_DESTROYED:		
			case	AUTOSAG_LAST:			INT3;	break;
		}


		GroupItterator gi(shape,Anim);
		gi++;
		AirStrucPtr	escortee=fly.leadflight,grpleader=NULL,flightleader=NULL,last=NULL;
		while (totalac--)
		{
			if (!gi.AnimDataMAD().IsInvisible)
			{
				gi.AnimDataMAD().IsInvisible=true;
				AirStrucPtr p=ActivateACFromSag(gi);
				assert(p,"oops! not got an aircraft to expand to!");
				Persons3::sagexpcounts[actype].numactive++;
				p->fly.originalformpos=(InWing)wingnum+(InForm)groupnum;
				p->formpos=(InWing)wingnum+(InForm)flightnum;
				p->follower=NULL;p->fly.nextflight=NULL;
				if (!grpleader)
				{
					fly.expandedsag=p;
					p->leader=NULL;p->fly.leadflight=escortee;
					flightleader=grpleader=p;
					p->formpos=FormationIndexMIN;
				}
				else
				if (!flightleader)
				{
					p->leader=NULL;p->fly.leadflight=grpleader;
					last->fly.nextflight=p;
					flightleader=p;
					p->formpos=*(InForm)flightnum;
				}
				else
				{
					p->leader=flightleader;p->fly.leadflight=grpleader;
					last->follower=p;
				}
				p->World=World;
				p->World+=gi.delta;
				if(p->fly.pModel)
				{	p->fly.pModel->Pos.x = p->World.X;	p->fly.pModel->Pos.y = p->World.Y;	p->fly.pModel->Pos.z = p->World.Z;	}
				p->ai.submethod<<=ai.submethod;

				p->Status = Status;
				p->fly.expandedsag=this;
				p->fly.callname=fly.callname;	  
				p->fly.callnum=(groupnum)*5+wingnum;
				p->SetLettering(lettering+0x10000*(flightnum*perfl+wingnum));
				p->ai.pilotnum<<=ai.pilotnum;
				p->movecode=separatemovecode;
				p->ai.diaryptr = ai.diaryptr;
				p->ai.homebase = ai.homebase;
				p->ai.manoeuvre <<= ai.manoeuvre;
				p->ai.ManStep  <<= ai.ManStep;
				p->manoeuvretime = manoeuvretime;
				p->ai.unfriendly = NULL;
				p->information = IF_OUT_POS;

				if((ai.unfriendly) && (ai.unfriendly->Status.size == AIRSTRUCSIZE))
				{
					AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
					if((unf->fly.numinsag) && (unf->fly.expandedsag))
					{
						bool stoploop = false;
						for(AirStrucPtr l = unf->fly.expandedsag; (l) && (!stoploop); l = l->fly.nextflight)
							for(AirStrucPtr f = l; (f) && (!stoploop); f = f->Follower())
								if((!f->ai.attacker) && (!f->Status.deadtime))
								{
									p->ai.unfriendly = f;
									f->ai.attacker = p;
									stoploop = true;
								}
						if(!stoploop)
							p->ai.unfriendly = unf->fly.expandedsag;
					}
					else
						p->ai.unfriendly = ai.unfriendly;
				}

				AircraftAnimData* adptr = (AircraftAnimData*)(p->Anim);
				if(		(p->movecode == AUTO_WAIT4TIME)
					||	((p->movecode == AUTO_TAKEOFF) && (p->ai.ManStep < 5))
					||	((p->movecode == AUTO_LANDING) && (p->ai.ManStep > 1))	)
				{
					p->fly.pModel->GearDown(p);
					if(p->movecode == AUTO_LANDING)
						adptr->acflaps = 255;
					else
						adptr->acflaps = 0;

					if(p->vel_ < p->classtype->landingspeed)
					{
						p->fly.pModel->GroundHeight = p->ai.homebase->World.Y;
						p->World.Y = p->fly.pModel->GroundHeight + p->classtype->deckshunt;
						p->pitch = p->classtype->deckangle;
					}
				}
				else
				{
					adptr->acleglowerl = 255;
					adptr->acleglowerr = 255;
					adptr->acflaps	   = 0;
				}
				SHAPE.BombBayDoors(p, ANIM_BOMBDOORS_CLOSE, true);

				currworld->AddToWorld(p);
#ifdef _OLDWORLD
				p->OldWorld = p->World;
				p->OldSector = currworld->GetSector(p);
#endif
				last=p;
			}
			else
				NOP;
			gi++;
			wingnum+=1;
			if (wingnum==perfl)
			{
				if (flightleader)
				{
					last=flightleader;
					flightleader=NULL;
				}
				else
				{
					last = grpleader;
					while(last->fly.nextflight)
						last = last->fly.nextflight;
				}
				wingnum=0;
				flightnum++;
				groupnum++;
			}
		}

		for(int i = 0; i < ArtInt::ACARRAYSIZE; i++)
			if((ArtInt::ACArray[i]) && (ArtInt::ACArray[i] != this))
				for(AirStrucPtr lac = ArtInt::ACArray[i]->fly.expandedsag; lac; lac = lac->fly.nextflight)
					for(AirStrucPtr fac = lac; fac; fac = fac->Follower())
						if(fac->ai.unfriendly == this)
						{
							bool stoploop = false;
							for(AirStrucPtr l = fly.expandedsag; (l) && (!stoploop); l = l->fly.nextflight)
								for(AirStrucPtr f = l; (f) && (!stoploop); f = f->Follower())
									if((!f->Status.deadtime) && (!f->ai.attacker))
									{
										fac->ai.unfriendly = f;
										f->ai.attacker = fac;
										stoploop = true;
									}
							if(!stoploop)
								fac->ai.unfriendly = fly.expandedsag;
						}

		Status.deadtime = 0;	

#ifndef NDEBUG
		int newsize = Art_Int.CountSquadronSize(this);
		if(newsize != sagsize)
			INT3;
#endif
		DoSAGChecks();
		DoAllSAGChecks();

		return grpleader;
	}

#ifndef NDEBUG
	if(sagsize != Art_Int.CountSquadronSize(this))
		INT3;
#endif
	DoSAGChecks();
	DoAllSAGChecks();

	return NULL;
}

AirStrucPtr AirStruc::ActivateACFromSag(GroupItterator& gi)
{

	AirStrucPtr currac=NULL;

	PlaneTypeSelect actype=classtype->planetext;
	if (actype>PT_GER_NONFLY)
		actype=PT_GER_NONFLY;
	ClassPtr	classtype=this->classtype;
	Persons3::SagExpansionCounter* secp=&Persons3::sagexpcounts[actype];
	if (actype<PT_GER_NONFLY)
	{
		if (currac==NULL)
			for (int d=secp->numavailable-secp->numactive,i=secp->basenum+secp->numactive;d--;i++)
			{
				AirStrucPtr p=Persons2::ConvertPtrUID(UniqueID(i));
				if (p && p->movecode==AUTO_SPAREAC && p->classtype==classtype)
				{	currac=p;break;	}
			}
		if (currac==NULL)
			for (int d=secp->numactive,i=secp->basenum;d--;i++)
			{
				AirStrucPtr p=Persons2::ConvertPtrUID(UniqueID(i));
				if (p && p->movecode==AUTO_SPAREAC && p->classtype==classtype)
				{	currac=p;break;	}
			}
		if (currac==NULL)
			for (int d=secp->basenum-SagBAND,i=SagBAND;d--;i++)
			{
				AirStrucPtr p=Persons2::ConvertPtrUID(UniqueID(i));
				if (p && p->movecode==AUTO_SPAREAC && p->classtype==classtype)
				{	currac=p;break;	}
			}
		if (currac==NULL)
			for (int d=SagBANDEND-(secp->basenum+secp->numavailable),i=secp->basenum+secp->numavailable;d--;i++)
			{
				AirStrucPtr p=Persons2::ConvertPtrUID(UniqueID(i));
				if (p && p->movecode==AUTO_SPAREAC && p->classtype==classtype)
				{	currac=p;break;	}
			}
	}
	else
	{
		if (currac==NULL)
			for (int d=secp->numavailable-secp->numactive,i=secp->basenum+secp->numactive;d--;i++)
			{
				AirStrucPtr p=Persons2::ConvertPtrUID(UniqueID(i));
				if (p && p->movecode==AUTO_SPAREAC && p->classtype->planetext>=PT_GER_NONFLY)
				{	currac=p;break;	}
			}
		if (currac==NULL)
			for (int d=secp->numactive,i=secp->basenum;d--;i++)
			{
				AirStrucPtr p=Persons2::ConvertPtrUID(UniqueID(i));
				if (p && p->movecode==AUTO_SPAREAC && p->classtype->planetext>=PT_GER_NONFLY)
				{	currac=p;break;	}
			}
		if (currac==NULL)
			for (int d=secp->basenum-SagBAND,i=SagBAND;d--;i++)
			{
				AirStrucPtr p=Persons2::ConvertPtrUID(UniqueID(i));
				if (p && p->movecode==AUTO_SPAREAC && p->classtype->planetext>=PT_GER_NONFLY)
				{	currac=p;break;	}
			}
		if (currac==NULL)
			for (int d=SagBANDEND-(secp->basenum+secp->numavailable),i=secp->basenum+secp->numavailable;d--;i++)
			{
				AirStrucPtr p=Persons2::ConvertPtrUID(UniqueID(i));
				if (p && p->movecode==AUTO_SPAREAC && p->classtype->planetext>=PT_GER_NONFLY)
				{	currac=p;break;	}
			}
	}

#ifndef NDEBUG
	if((currac->uniqueID.count < RealAcBAND) || (currac->uniqueID.count >= RealAcBANDEND))
		INT3;
#endif

	if (currac)
	{
		currworld->RemoveFromWorld(currac);
		Persons3::SagExpansionCounter::totalexpanded++;
		currac->classtype=classtype;
		currac->shape=currac->classtype->visible;

		currac->follower=
			currac->fly.nextflight=NULL;
		currac->leader=
			currac->fly.leadflight=NULL;
		currac->formpos=FormationIndexMIN;
		currac->ai.unfriendly=NULL;
		for(int n = 0; n < 4; n++)
			currac->ai.spottedunfriendly[n] = NULL;
		currac->ai.attacker=NULL;
		currac->ai.homebase=NULL;
		currac->duty<<=duty;
		currac->fly.numinsag=0;
		currac->fly.expandedsag=NULL;
		for(SWord i = 0; i < 4; i++)
			currac->fly.fuel_content[i] = fly.fuel_content[i];

		currac->sentexpanded=FALSE;
		currac->sentcontracted=FALSE;
		currac->nationality=(Nationality)nationality;
		currac->waypoint=waypoint;
		currac->information = IF_ALLBAD;		
		currac->vel_=vel_;
		currac->vel_x =vel_x;					
		currac->vel_y =vel_y;					
		currac->vel_z =vel_z;
		currac->fly.cpitch = fly.cpitch;		
		currac->fly.aileron = fly.aileron;						
		currac->fly.elevator = fly.elevator;					
		currac->fly.rudder = fly.rudder;						
		currac->weap.ShootDelay=0;
		currac->fly.callname=fly.callname;	  
		currac->fly.callnum=fly.callnum;
		currac->ai.pilotnum<<=ai.pilotnum;
		currac->roll=roll;
		currac->hdg=hdg;
		currac->pitch=pitch;
  		currac->fly.rpm = fly.rpm;
		currac->fly.thrustpercent = fly.thrustpercent;
		currac->ai.manoeuvre=MANOEUVRE_SELECT;
		currac->manoeuvretime=0;
		currac->ai.ManStep=PHASE0;
		currac->slowdownleader=FALSE;
		currac->formation=formation;
		currac->CommsOwner=UID_NULL;
		currac->ai.morale=ai.morale;
		currac->ai.radiosilent<<=ai.radiosilent;
		currac->ai.elementtactics = ai.elementtactics;
		currac->ai.squadrontactics = ai.squadrontactics;
		currac->ai.flighttactics = ai.flighttactics;
		currac->ai.combatskill=ai.combatskill;
		currac->ai.eventlog=ai.eventlog;
		currac->World.X=World.X;
		currac->World.Y=World.Y;
		currac->World.Z=World.Z;

		SHAPE.ResetAnimData_NewShape(currac,currac->shape,0,false);
		animptr _gad2 = gi.GetAnimData();
		SHAPE.SAGtoAC(_gad2, currac->Anim);

		if (Three_Dee.livelist)
			if((*Three_Dee.livelist).sleeplist -= currac)
				*Three_Dee.livelist += currac;
	}
	return currac;
}

int SAGairgrp::FakeDamage(UniqueID target,int numattacks,PlaneTypeSelect attackertype,UniqueID reportsuccess)
{
	numattacks=MathLib::SquareRoot(5*numattacks*(attackertype+1)*(attackertype+1)/(PT_JU87*PT_JU87));
	TargetGroupPtr tg;
	if ((tg=Node_Data[target])!=NULL)
	{
		tg->SetDamage(tg->truestatus+numattacks,false,reportsuccess);
		return tg->PlayerStatus();
	}
	return 50;
}

int	SAGairgrp::GetRefuellingTime(SquadNum sq)
{
	if (sq>SQ_LW_START)
		return	15*SECSPERMIN;
	UniqueID myhome=Node_Data[sq].homeairfield;
	TargetFighterField* tff=Node_Data[myhome];
	int	numlanding=1;
	for (BritSquadron*	bsp=Node_Data.squadron;bsp->squadron;bsp++)
		if (	bsp->squadron!=sq
			&&	bsp->homeairfield==myhome
			&&	bsp->totestatus==Profile::PS_REFUELLING
			)
			numlanding++;
	int	maxsquads=tff->maxsquads-1;
	if (maxsquads)
		maxsquads=maxsquads-maxsquads*tff->subdamagelevels[tff->SDL_FUEL]/100;
	if (maxsquads)
		if (maxsquads>=numlanding)
			return	15*SECSPERMIN;
		else
			return ((numlanding/maxsquads+1)*15*SECSPERMIN);
	else
		return	60*SECSPERMIN;

}


void	Profile::ApplyDiaryLosses()
{
	if (squadlist[0].diaryentry!=0xffffffff)
		for (int s=0,max=squadlist,delta;s<max;s+=delta)
		{
			delta=1;
			while (s+delta<max && squadlist[s].squadnum==squadlist[s+delta].squadnum)
				delta++;
			squadlist[s].ApplyDiaryLosses(delta);
		}
	else
		assert(packagestatus==PS_COMPLETE && squadlist[0].instance==UID_NULL);

}

void	Profile::Squad::ApplyDiaryLosses(int moreslots)
{
	SquadronBase*	squaddiary=Squad_Diary.GetDiaryPtr(diaryentry);
	int	sdlosses=squaddiary->numlosses;
	int	sdpilotlosses=squaddiary->numpilotslost;
	if (Squadron().AcType()>=PT_GER_NONFLY)
		sdpilotlosses*=0.2;
	else
	if (Squadron().AcType()>=PT_ME110)
		sdpilotlosses*=0.5;
	int	sddamage=squaddiary->numacdamaged;
	for (int sl=0;sl<moreslots;sl++)
	{
		sdpilotlosses-=this[sl].numpilotslost;
		sddamage-=this[sl].numacrecoveredlow+this[sl].numacrecoveredmed+this[sl].numacrecoveredbad;
		sdlosses-=this[sl].numacditched-(this[sl].numacrecoveredmed+this[sl].numacrecoveredbad);
	}
	if (squaddiary->leaderkilled==LK_1ST)
		this[0].leaderlost=1;
	int	stopcounter=15;
	while (sdlosses>0)
	{
		int	slot=Math_Lib.rnd(moreslots);
		if (this[slot].numacleft)
		{
			this[slot].numacleft--;
			this[slot].numacditched++;
			if (sdpilotlosses>0)
				if (Math_Lib.rnd(sdlosses)<sdpilotlosses)
				{
					this[slot].numpilotslost++;
					sdpilotlosses--;
				}
			sdlosses--;
			stopcounter=15;
		}
		else
			if (this[slot].numacrecoveredbad>0)
			{
				this[slot].numacrecoveredbad--;
				sdlosses--;
				sddamage++;
				stopcounter=15;

			}
			else
				if (this[slot].numacrecoveredmed>0)
				{
					this[slot].numacrecoveredmed--;
					sdlosses--;
					sddamage++;
					stopcounter=15;
				}
		if (stopcounter--==0)
		{
			INT3;
			break;
		}
	}
	stopcounter=15;
	while (sdpilotlosses>0)
	{
		int	slot=Math_Lib.rnd(moreslots);
		if (this[slot].numacditched-(this[slot].numacrecoveredbad+this[slot].numacrecoveredmed)>0)
		{
			this[slot].numpilotslost++;
			sdpilotlosses--;
			stopcounter=15;
		}
		if (stopcounter--==0)
		{
			INT3;
			break;
		}
	}

	while (sddamage>0)
	{
		int	slot=Math_Lib.rnd(moreslots);
		if (this[slot].numacleft-this[slot].numacrecoveredlow>0)
		{
			if (Math_Lib.rnd(this[slot].numacleft)>this[slot].numacditched)
			{
				this[slot].numacleft--;
				this[slot].numacditched++;
				if (Math_Lib.rnd()>0xC000)
					this[slot].numacrecoveredbad++;
				else
					this[slot].numacrecoveredmed++;
			}
			else
				this[slot].numacrecoveredlow++;
			sddamage--;
			stopcounter=15;
		}
		if (stopcounter--==0)
		{
			INT3;
			break;
		}
	}
}

void	Profile::ApplyFlyingLossesDiary()
{
	for (int s=0,max=squadlist;s<max;s++)
		if (squadlist[s].diaryentry != 0xffffffff)
		{
			int diaryentry=squadlist[s].diaryentry;
			::Squadron& squadron=squadlist[s].Squadron();

			SquadronBase*	squaddiary=Squad_Diary.GetDiaryPtr(diaryentry);
			if (squaddiary->squadnum >= SQ_LW_START)
			{
				Diary::Gruppen*	gptr = (Diary::Gruppen*)squaddiary;
				
				MMC.thisweekreview.Note(squadron.AcType(),PT_SPIT_A,gptr->kills[0]);
				MMC.thisweekreview.Note(squadron.AcType(),PT_HURR_A,gptr->kills[1]);
			}
			else
			{
				Diary::Squadron*	sptr = (Diary::Squadron*)squaddiary;

				MMC.thisweekreview.Note(squadron.AcType(),PT_ME109,sptr->kills[0]);
				MMC.thisweekreview.Note(squadron.AcType(),PT_ME110,sptr->kills[1]);
				MMC.thisweekreview.Note(squadron.AcType(),PT_JU87,sptr->kills[2]);
				MMC.thisweekreview.Note(squadron.AcType(),PT_DO17,sptr->kills[3]);
				MMC.thisweekreview.Note(squadron.AcType(),PT_JU88,sptr->kills[4]);
				MMC.thisweekreview.Note(squadron.AcType(),PT_HE111,sptr->kills[5]);
			}
			if (squaddiary->squadnum<SQ_LW_START)
			{
				Diary::Intercept*	squadintercept=Squad_Diary.GetIntercept(squaddiary);
				Diary::RaidGroup* raidgroup=Squad_Diary.GetRaidGroup(squadintercept);
				if (Squad_Diary.GetFirstSquadron(raidgroup))
					squadron.periodstatus=squadron.GOT_ACTION;	  
			}
			else
			{
				Diary::RaidGroup* raidgroup=Squad_Diary.GetRaidGroup(squaddiary);
				if (Squad_Diary.GetFirstIntercept(raidgroup))
					squadron.periodstatus=squadron.GOT_ACTION;	  
			}
			{ extern int g_tally_diary_raf_lost,g_tally_diary_lw_lost,g_tally_diary_raf_pilots; if (squaddiary->squadnum<SQ_LW_START) { g_tally_diary_raf_lost+=squaddiary->numlosses; g_tally_diary_raf_pilots+=squaddiary->numpilotslost; } else g_tally_diary_lw_lost+=squaddiary->numlosses; }
			int kills=0,losses=0,pilotlosses=0;
			Diary::Squadron* squaddiarydetail=(Diary::Squadron*)squaddiary;
			losses=squaddiary->numlosses;
			squadron.ModifyMoraleAcCombat(squadron.GOT_LOSSES,losses);
			int acleft=(squaddiary->noaclaunched-losses);
			if (acleft)
			{
				if (squaddiary->squadnum<SQ_LW_START)
					kills=	squaddiarydetail->kills[0]
						+	squaddiarydetail->kills[1]
						+	squaddiarydetail->kills[2]
						+	squaddiarydetail->kills[3]
						+	squaddiarydetail->kills[4]
						+	squaddiarydetail->kills[5];
				else
					kills=	squaddiarydetail->kills[0]
						+	squaddiarydetail->kills[1]
						+	squaddiarydetail->kills[2];
				if (kills>acleft)
					kills=acleft;
   				squadron.ModifyMoraleAcCombat(squadron.OTHER_GOTKILL,kills);
			}
			if (squaddiary->leaderkilled==LK_1ST)
				squadron.ModifyMoraleAcCombat(squadron.LEAD_KILLED);
			else
				if (Math_Lib.rnd(30)<kills)
					squadron.ModifyMoraleAcCombat(squadron.LEAD_GOTKILL);


			for (int s2=s;s2<max;s2++)
				if (diaryentry==squadlist[s2].diaryentry)
					squadlist[s2].diaryentry=0;
		}
}

void	Profile::Squad::ApplyFlyingLosses(int acbitslaunched)
{

	::Squadron& squadron=Squadron();

	{
		static const char* trs=getenv("BOB_TRACE_RAFSTR");
		if (trs && atoi(trs)>=3 && squadron.squadron<SQ_LW_START)
			fprintf(stderr,"[rafstr-loss] date=%ld sq=%d left=%d ditched=%d low=%d med=%d bad=%d pilotslost=%d | before ac=%d q=%d s=%d pil=%d\n",(long)MMC.currdate,(int)squadron.squadron,(int)numacleft,(int)numacditched,(int)numacrecoveredlow,(int)numacrecoveredmed,(int)numacrecoveredbad,(int)numpilotslost,(int)squadron.acavail,(int)squadron.acquickrepairable,(int)squadron.acslowrepairable,(int)squadron.pilotsavail);
	}
	MMC.thisweekreview.Note(squadron.AcType(),PeriodReview::DESTROY,numacditched-numacrecoveredmed);
	MMC.thisweekreview.Note(squadron.AcType(),PeriodReview::DAMAGE,numacrecoveredlow+numacrecoveredmed);
#if defined(BOB_LINUX)
	if (!getenv("BOB_NO_BDG_ACCOUNT") && int(squadron.acavail) < int(numacditched+numacrecoveredlow))
	{
		if (getenv("BOB_TRACE_ACCOUNT"))
			fprintf(stderr, "[account] squadron %d: %d available, %d lost -> 0 (was going to wrap)\n",
			        (int)squadnum, (int)squadron.acavail, (int)(numacditched+numacrecoveredlow));
		squadron.acavail=0;
	}
	else
#endif
	squadron.acavail-=numacditched+numacrecoveredlow;
	squadron.acquickrepairable+=numacrecoveredlow;
	squadron.acslowrepairable+=numacrecoveredmed;
	if (squadron.squadron<SQ_LW_START)
		if (squadron.AcType()==PT_SPIT_A || squadron.AcType()==PT_SPIT_B)
			Node_Data.production[PT_SPIT_A].scrappedaircraft+=numacrecoveredbad;
		else
			Node_Data.production[PT_HURR_A].scrappedaircraft+=numacrecoveredbad;
	if (squadron.pilotsavail>=numpilotslost)
		squadron.pilotsavail-=numpilotslost;
	else
		squadron.pilotsavail=0;
	squadron.pilotlosses+=numpilotslost;
	if (squadnum>SQ_LW_START)
	{
		Gruppen* gr=squadron;
		if (gr->AcType()<PT_JU87)
		{
			if (numacditched>4 || numacrecoveredlow+numacrecoveredmed>8)
				gr->periodsuntilready-=1;
		}
		else
		{
			if (numacditched>2 || numacrecoveredlow+numacrecoveredmed>3)
				gr->periodsuntilready-=1;
		}
	}
	else
	{
		BritSquadron* sq=squadron;
		sq->usedacbits&=~acbitslaunched;
	}

}

int AirStruc::SAGCountSquadronSize()
{
	GroupItterator gi(shape,Anim);
	gi++;
	int numac = 0;
	while(gi)
	{
		if(!gi.AnimDataMAD().IsInvisible)
			numac++;
		gi++;
	}
	return(numac);
}

void AirStruc::DoSAGChecks()
{
#ifndef _NDEBUG
	if(fly.numinsag)
	{
		if(fly.expandedsag)
		{
			switch(movecode)
			{
				case AUTOSAG_TRACKEXPFOLLOW:
				case AUTOSAG_TRACKEXPCOMBAT:
					break;
				default:
					INT3;
			}

			GroupItterator gi(shape,Anim);
			gi++;
			int totalac = fly.numinsag;
			while (totalac--)
			{
				if(!gi.AnimDataMAD().IsInvisible)
					INT3;
				gi++;
			}
		}
		else
		{
			switch(movecode)
			{
				case AUTOSAG_TRACKEXPFOLLOW:
				case AUTOSAG_TRACKEXPCOMBAT:
				case AUTO_DEATHSEQUENCE:
				case AUTO_SPIRAL2GROUND:
				case AUTOSAG_LAST:
					INT3;
			}

			GroupItterator gi(shape,Anim);
			gi++;
			int totalac = fly.numinsag;
			int elementson = 0;
			while (totalac--)
			{
				if(!gi.AnimDataMAD().IsInvisible)
					elementson++;
				gi++;
			}
			if((movecode != AUTOSAG_DESTROYED) && (!elementson))
				INT3;
			if((movecode == AUTOSAG_DESTROYED) && (elementson))
				INT3;
		}
	}
#endif	
}

void AirStruc::DoAllSAGChecks()
{
#ifndef _NDEBUG

#ifdef _DOALLSAGCHECKS

	DoSAGChecks();

	for(AirStrucPtr sag = AirStrucPtr(SAGList); sag; sag = AirStrucPtr(sag->nextmobile))
	{
		AirStrucPtr Leader     = sag->Leader();
		AirStrucPtr Follower   = sag->Follower();
		AirStrucPtr LeadFlight = sag->fly.leadflight;
		AirStrucPtr NextFlight = sag->fly.nextflight;
		AirStrucPtr Unfriendly = NULL;
		if((sag->ai.unfriendly) && (sag->ai.unfriendly->Status.size == AIRSTRUCSIZE))
			Unfriendly = AirStrucPtr(sag->ai.unfriendly);
		AirStrucPtr Attacker   = sag->ai.attacker;
		AirStrucPtr ExpandedSag = sag->fly.expandedsag;
		int NumInSag = sag->fly.numinsag;

		if(		(sag->fly.numinsag) && (!sag->fly.expandedsag) && (sag->Status.deadtime)
			&&	(Art_Int.CountSquadronSize(sag)) && (sag->movecode != AUTOSAG_DEATHGLIDE)	)
			INT3;

		if((sag->fly.numinsag) && (!sag->fly.expandedsag) && (!sag->Status.deadtime) && (!Art_Int.CountSquadronSize(sag)))
			INT3;

		if((sag->Status.deadtime) && (sag->fly.numinsag) && (sag->movecode != AUTOSAG_DESTROYED) && (sag->movecode != AUTOSAG_DEATHGLIDE))
			INT3;

		if(		(sag->Status.deadtime) && (!sag->fly.numinsag) 
			&&	(sag->movecode != AUTO_SPAREAC)
			&&	(sag->movecode != AUTO_NOPPILOT)
			&&	(sag->movecode != AUTO_SPIRAL2GROUND)
			&&	(sag->movecode != AUTO_DEATHSEQUENCE)
			&&	(sag->movecode != AUTO_DEATHGLIDE)
			&&	(sag->movecode != AUTO_HITWATER)
			&&	(sag->movecode != AUTO_CRASHSKID)
			&&	(sag->movecode != AUTO_CRASHROLL)
			&&	(sag->movecode != AUTO_CRASHONEWHEEL)
			&&	(sag->movecode != AUTO_CRASHNOSE)
			&&	(sag->movecode != AUTO_CRASHFLIP)
			&&	(sag->movecode != AUTO_CRASHTUMBLE)		)	
			INT3;

		if(		(sag->fly.numinsag) && (!sag->ai.unfriendly)
			&&	((sag->movecode == AUTO_COMBAT))	)
			INT3;

		if((sag->ai.attacker) && (sag->ai.attacker->ai.unfriendly != sag))
			INT3;
		
		if(		(sag->fly.numinsag) && (sag->fly.expandedsag)
			&&	((sag->movecode != AUTOSAG_TRACKEXPFOLLOW) && (sag->movecode != AUTOSAG_TRACKEXPCOMBAT))	)
			INT3;

		if(		((!sag->fly.numinsag) || (!sag->fly.expandedsag))
			&&	((sag->movecode == AUTOSAG_TRACKEXPFOLLOW) || (sag->movecode == AUTOSAG_TRACKEXPCOMBAT))	)
			INT3;

		if((!sag->fly.numinsag) && (sag->ai.attacker) && (sag->ai.attacker->fly.numinsag))
			INT3;

		if((sag->fly.numinsag) && (sag->fly.expandedsag) && (sag->ai.attacker) && (!sag->ai.attacker->fly.numinsag))
			INT3;

		if(		(!sag->fly.numinsag)
			&&	(sag->ai.unfriendly) && (sag->ai.unfriendly->Status.size == AIRSTRUCSIZE)
			&&	(AirStrucPtr(sag->ai.unfriendly)->fly.numinsag) && (AirStrucPtr(sag->ai.unfriendly)->fly.expandedsag)	)
			INT3;

		if(		(sag->fly.numinsag) && (sag->classtype->aerobaticfactor != AEROBATIC_LOW)
			&&	(sag->ai.unfriendly) && (sag->ai.unfriendly->Status.size == AIRSTRUCSIZE)
			&&	(!AirStrucPtr(sag->ai.unfriendly)->fly.numinsag)	)
			INT3;

		if(		(!sag->fly.numinsag) && (sag->fly.expandedsag) && (!sag->Status.deadtime)
			&&	(sag->FindFormpos0() != sag->fly.expandedsag->fly.expandedsag)	)
			INT3;


		if(		(!sag->fly.expandedsag) && (sag->Status.deadtime)
			&&	(	(sag->leader) || (sag->follower) || (sag->fly.leadflight) || (sag->fly.nextflight)
				||	(sag->ai.unfriendly) || (sag->ai.attacker)	)	)
			INT3;

		if(		((sag->leader)         && (!sag->Leader()->fly.expandedsag)       && (sag->Leader()->Status.deadtime))
			||	((sag->follower)       && (!sag->Follower()->fly.expandedsag)     && (sag->Follower()->Status.deadtime))
			||	((sag->fly.leadflight) && (!sag->fly.leadflight->fly.expandedsag) && (sag->fly.leadflight->Status.deadtime))
			||	((sag->fly.nextflight) && (!sag->fly.nextflight->fly.expandedsag) && (sag->fly.nextflight->Status.deadtime))	
			||	((sag->ai.attacker)    && (!sag->ai.attacker->fly.expandedsag)    && (sag->ai.attacker->Status.deadtime))	)
			INT3;

		if(		(sag->ai.unfriendly) && (sag->ai.unfriendly->Status.size == AIRSTRUCSIZE)
			&&	(!AirStrucPtr(sag->ai.unfriendly)->fly.expandedsag) && (AirStrucPtr(sag->ai.unfriendly)->Status.deadtime)	)
			INT3;

		if((sag->movecode == AUTO_BOMB) && (sag->ai.unfriendly) && (sag->ai.unfriendly->Status.size == AIRSTRUCSIZE))
			INT3;

		if((sag->movecode == AUTO_BOMB) && (sag->nationality == NAT_RAF))
			INT3;

		if((sag->fly.expandedsag) && (sag->movecode == AUTO_NOPPILOT))
			INT3;

		if((sag->ai.attacker) && (sag->ai.attacker->classtype->aerobaticfactor == AEROBATIC_LOW))
			INT3;

		if((sag->classtype->aerobaticfactor == AEROBATIC_LOW) && (sag->ai.unfriendly) && (sag->ai.unfriendly->Status.size == AIRSTRUCSIZE))
			INT3;

		if(		(sag->ai.unfriendly) && (sag->ai.unfriendly->Status.size == AIRSTRUCSIZE) 
			&&	(AirStrucPtr(sag->ai.unfriendly)->nationality == sag->nationality)		)
			INT3;

		if(sag->fly.numinsag)
		{
			GroupItterator gi(sag->shape, sag->Anim);
			if(!gi.AnimDataMAD().IsInvisible)
				INT3;
		}

		if(sag->fly.numinsag)
			SimpleAircraftAnimData* adptr = (SimpleAircraftAnimData*)sag->Anim;
			
		if(!sag->fly.numinsag)
			AircraftAnimData* adptr = (AircraftAnimData*)sag->Anim;
			
		if((!sag->fly.numinsag) && (sag->fly.expandedsag) && (sag != Persons2::PlayerSeenAC))
		{
			bool foundme = false;
			for(AirStrucPtr ld = sag->fly.expandedsag->fly.expandedsag; ld; ld = ld->fly.nextflight)
				for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
					if(ac == sag)
						foundme = true;
			if(!foundme)
				INT3;
		}

		if((sag->movecode == AUTOSAG_DESTROYED) && (sag->SAGCountSquadronSize()))
			INT3;

		if(		(sag != this) && (sag->fly.expandedsag != this)
			&&	(sag->ai.unfriendly) && (sag->ai.unfriendly->Status.size == AIRSTRUCSIZE)
			&&	(sag->movecode != AUTO_COMBAT) && (sag->movecode != AUTO_PRECOMBAT)
			&&	(sag->movecode != AUTOSAG_COMBATCIRCLES)
			&&	(sag->movecode != AUTOSAG_TRACKEXPCOMBAT) && (sag->movecode != AUTOSAG_TRACKEXPFOLLOW)	)
			INT3;

		if(		(sag->ai.unfriendly) && (sag->ai.unfriendly->Status.size != AIRSTRUCSIZE)
			&&	(		(sag->movecode != AUTO_BOMB) && (sag->movecode != AUTOSAG_BOMBAPPROACH)
					&&	(!((sag->fly.expandedsag) && (sag->fly.expandedsag->movecode == AUTO_BOMB))))	)
			INT3;

		if((sag->fly.numinsag) && (!sag->nextmobile))
			sag = AirStrucPtr(ACList);
	}

	if((Persons2::PlayerSeenAC) && (Persons2::PlayerSeenAC->fly.expandedsag))
	{
		int totalactive = 0;
		for(int i = PT_BRIT_FLYABLE; i <= PT_GER_NONFLY; i++)
		{
			int numactive = 0;
			for(AirStrucPtr ac = AirStrucPtr(ACList); ac; ac = AirStrucPtr(ac->nextmobile))
				if((ac->movecode != AUTO_SPAREAC) && (ac != Persons2::PlayerGhostAC))
				{
					PlaneTypeSelect actype = ac->classtype->planetext;	
					if(actype > PT_GER_NONFLY)	
						actype = PT_GER_NONFLY;	
					if(actype == i)
						numactive++;	
				}

			if(numactive != Persons3::sagexpcounts[i].numactive)
				INT3;

			totalactive += numactive;
		}
		if(totalactive != Persons3::SagExpansionCounter::totalexpanded)
			INT3;
	}

#endif

#endif	
}

void AirStruc::ClearUpAI()
{
	for(AirStrucPtr ac = AirStrucPtr(ACList); ac; ac = AirStrucPtr(ac->nextmobile))
	{
		if(		(ac->ai.unfriendly) && (ac->ai.unfriendly->Status.size == AIRSTRUCSIZE)
			&&	(ac->movecode != AUTO_COMBAT) && (ac->movecode != AUTO_PRECOMBAT) && (ac->movecode != AUTOSAG_COMBATCIRCLES) && (ac->movecode != AUTOSAG_TRACKEXPCOMBAT)	)
		{
			if(AirStrucPtr(ac->ai.unfriendly)->ai.attacker == ac)
				AirStrucPtr(ac->ai.unfriendly)->ai.attacker = NULL;
			ac->ai.unfriendly = NULL;
		}

		if(		(ac->ai.unfriendly) && (ac->ai.unfriendly->Status.size != AIRSTRUCSIZE)
			&&	((ac->movecode != AUTO_BOMB) && (!((ac->fly.expandedsag) && (ac->fly.expandedsag->movecode == AUTO_BOMB))))	)
			ac->ai.unfriendly = NULL;
	
		if((!ac->fly.numinsag) && (!ac->nextmobile) && (SAGList))
			ac = AirStrucPtr(SAGList);
	}
	DoAllSAGChecks();
}

#if defined(BOB_LINUX)
void bob_ground_log_sags(long f)
{
	for (int i=SagBAND;i!=SagBANDEND;i++)
	{
		AirStrucPtr as=(AirStrucPtr)Persons2::ConvertPtrUID(UniqueID(i));
		if (!as || as->fly.expandedsag || !as->classtype) continue;
		int mc=as->movecode;
		bool ground = mc==AUTOSAG_WAITTAKEOFF || mc==AUTOSAG_REFUELLING || mc==AUTOSAG_LAST
			|| (mc==AUTOSAG_TAKEOFF && as->ai.ManStep<=PHASE3) || (mc==AUTOSAG_LANDING && as->ai.ManStep>=6);
		if (!ground) continue;
		GroupItterator gi(as->shape,as->Anim);
		gi++;
		for (int k=0;k<as->fly.numinsag && gi;k++,gi++)
		{
			if (gi.AnimDataMAD().IsInvisible) continue;
			DOGROUP_PTR g=gi.GetGroupElt();
			COORDS3D p; p.X=as->World.X+g->xoffset; p.Y=as->World.Y+g->yoffset; p.Z=as->World.Z+g->zoffset;
			long agl=long(p.Y)-long(_Collide.GroundAltitude(p));
			const int cg=bob_coarse_ground_cm(p.X,p.Z); long aglc=cg>=0?long(p.Y)-cg:agl;
			fprintf(stderr,"[gsag] f=%ld id=%d k=%d pt=%d x=%ld z=%ld agl=%ld aglc=%ld hdg=%d v=%d mc=%d ms=%d n=%d\n",f,i,k,
				int(as->classtype->planetext),long(p.X),long(p.Z),agl,aglc,
				int(as->hdg),int(as->vel_),mc,int(as->ai.ManStep),int(as->fly.numinsag));
		}
	}
}
#endif

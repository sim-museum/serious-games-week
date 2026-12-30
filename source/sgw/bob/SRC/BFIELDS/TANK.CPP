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
#define F_SOUNDS
#define F_COMMON

			#include	"DOSDEFS.H"
			#include	"PERSONS2.H"
			#include	"SAVEGAME.H"
			#include	"MISSMAN2.H"
			#include	"ENUMBITS.M"
			#include	"MYMATH.H"
			#include	"MYTIME.H"
			#include	"MYERROR.H"	
			#include	"NODE.H"
#define	QUICKQUICKQUICK
			#include	"SQUICK1.H"
			#include	"GLOBREFS.H"  
			#include	"STUB3D.H"
			#include	"RCHATTER.H"
#include "MONOTXT.H"

MissMan	Miss_Man;
BITABLE(Persons2::BattlefieldType);
MATHABLE(Persons2::BattlefieldType);

#ifndef	NDEBUG
#define	_ALERTFUDGE_
#endif
inline UniqueID operator--(UniqueID& u,int) {return u=UniqueID(u-1);}
inline Persons2::BattlefieldType operator +=(Persons2::BattlefieldType& u,int i){return u=Persons2::BattlefieldType(u+i);}

UByte RndSq256()
{
	UWord rv=Math_Lib.rnd();
	rv=rv|(rv>>8);
	return (UByte)rv;
}

int	RndSq256(int v)
{
	return (v*RndSq256())>>8;
}
enum	{MIGDAYSOUTH,MIGDAYDIRECT,MIGDAYLATEBARCAP,MIGDAYALLBARCAP,MIGDAYBIGTRAIN};


FileNum	Persons2::FindNextBf (BattlefieldType &nextbftype)
{
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_BFIELD"))
	{
		static long c=0;
		fprintf(stderr,"[bfield] FindNextBf #%ld phase=0x%x\n",++c,(unsigned)nextbftype);
		fflush(stderr);
	}
#endif

	GR_movecode=AUTO_FOLLOWWP;
	UniqueIDBand	uidband;
	BattlefieldType	n;
	WayPointPtr	tmpitem;
	{
		GR_TruckMoveCode=GROUND_TAXI;
		GR_TakeOffTime = MMC.currtime;
	}
	GR_GlobalSkillMin = SKILL_NOVICE;
	GR_GlobalSkillMax = SKILL_MAX;
	switch (nextbftype & BFPHASESMASK)
	{
	case	MAINWORLDBF:
	{
		GR_BLUESKILLCONFIG=Save_Data.autopilotskillLW;
		GR_REDSKILLCONFIG=Save_Data.autopilotskillRAF;
		nextbftype = CONVOYBF;
		return(FIL_1_MAINWLD);
	}

	case	PLAYROUTEBF:
	{
		FileNum rv=FIL_NULL;
		switch (nextbftype)
		{
		case	PLAYROUTEBF:
		{
			if (Todays_Packages[0].packagestatus!=Profile::PS_SPARE)
			{
				Profile* prof=&Todays_Packages[Todays_Packages.hipack];
				int tn=prof->squadlist[Todays_Packages.hisquad].targetindex;
				if (tn<0) tn=0;
				GR_Pack_Target[0]=prof->packagetarget[tn].SGT;
				if (GR_Pack_Target[0]>=0x4000)
					GR_Pack_Target[0]=0;
				else
					if (GR_Pack_Target[0]>=SagBAND && GR_Pack_Target[0]<SagBANDEND)
					{
						int pt=GR_Pack_Target[0];
						GR_Pack_Target[0]=UID_NULL;
						for (int p=0;p<Profile::MAX_PACKS;p++)
							for (int s=0,max=Todays_Packages[p].squadlist.Max();s<max;s++)
								if (Todays_Packages[p][s].instance==pt)
								{
									GR_Pack_Target[0]=UniqueID(Todays_Packages[p].packagetarget[0]);
									s=max;
									p=Profile::MAX_PACKS;
								}
					}
				SquadNum sq=SquadNum(prof->squadlist[Todays_Packages.hisquad].squadnum);
				GR_Pack_Target[6]=Node_Data[sq].homeairfield;
				GR_Pack_Target[7]=Node_Data[sq].squadron;
			}
			else
			{
				GR_Pack_Target[0]=CSQuick1::quickdef.target;
				SquadNum sq=SquadNum(CSQuick1::quickdef.line[CSQuick1::quickdef.plside][CSQuick1::quickdef.plwave][CSQuick1::quickdef.plgrp].actype);
				UniqueIDBand	targband=GetBandFromUID(CSQuick1::quickdef.target);
				GR_Pack_Target[6]=Node_Data[sq].homeairfield;
				if (	CSQuick1::quickdef.currmissnum!=CSQuick1::quickdef.altmissnum 
					&& 	(targband==RAF_FighterAFBAND ||	 targband==LUF_FighterLF2BAND) 
					)
					GR_Pack_Target[6]=CSQuick1::quickdef.target;
				GR_Pack_Target[7]=Node_Data[sq].squadron;



			}
			{
				_Radio.phrase_groundcontroller=PHRASE_GROUNDCONTROLLERRAF0X-PHRASE_GROUNDCONTROLLERRAF;
				SquadNum sq=SquadNum(GR_Pack_Target[7]);
				if (sq>SQ_LW_START)
					_Radio.phrase_groundcontroller= Node_Data.geschwader[GruppenPtr(Node_Data[sq])->wadernum].luftflotte;
				else
				{
					TargetPtr trg=&Node_Data[UniqueID(GR_Pack_Target[6])];
					if (trg->IsA(Target::TSS_TargetAirfield))
					{
						TargetSectorField* sf=TargetFighterFieldPtr(*trg)->getsectoraf();
						if (sf->groupname==IDS_GROUP_11)
							if (sf->sectorname<=('f'&0xf))
								_Radio.phrase_groundcontroller= sf->sectorname;
					}
				}
			}
			TargetGroup* tg=NULL;
			if (GR_Pack_Target[0])
				tg=Node_Data[UniqueID(GR_Pack_Target[0])];
			if (tg)
			{
				GR_Pack_Target[1]=tg->secondaries[0];
				GR_Pack_Target[2]=tg->secondaries[1];
				GR_Pack_Target[3]=tg->secondaries[2];
				GR_Pack_Target[4]=tg->secondaries[3];
				GR_Pack_Target[5]=tg->secondaries[4];
			}
			else
			{
				GR_Pack_Target[1]=
					GR_Pack_Target[2]=
						GR_Pack_Target[3]=
							GR_Pack_Target[4]=
									GR_Pack_Target[5]=UID_NULL;
			}
		}
		break;
		case	TARGETDETBF:
			rv=Node_Data.TargetToBf(UniqueID(GR_Pack_Target[0]),false);
		break;
		case	TARGETMOBBF:
			rv=Node_Data.TargetToBf(UniqueID(GR_Pack_Target[0]),true);
		break;
		case	TAKEOFFDETBF:
			GR_Pack_Target[0]=GR_Pack_Target[6];
			rv=Node_Data.TargetToBf(UniqueID(GR_Pack_Target[0]),false);
		break;
		case	TAKEOFFMOBBF:
			GR_Pack_Target[0]=GR_Pack_Target[6];
			rv=Node_Data.TargetToBf(UniqueID(GR_Pack_Target[0]),true);
		break;
		case	TAKEOFFPTSBF:
		{
			GR_Pack_Target[0]=GR_Pack_Target[6];
			if (Node_Data[UniqueID(GR_Pack_Target[0])].IsA(Target::TSS_TargetAirfield))
			{
				TargetFighterField* tg=Node_Data[UniqueID(GR_Pack_Target[0])];
				rv=tg->taxibattlefield;
			}
		}
		break;
		case	SECTRG0DETBF:
			GR_Pack_Target[0]=GR_Pack_Target[1];
			rv=Node_Data.TargetToBf(UniqueID(GR_Pack_Target[0]),false);
		break;
		case	SECTRG0MOBBF:
			GR_Pack_Target[0]=GR_Pack_Target[1];
			rv=Node_Data.TargetToBf(UniqueID(GR_Pack_Target[0]),true);
		break;
		case	SECTRG1DETBF:
			GR_Pack_Target[0]=GR_Pack_Target[2];
			rv=Node_Data.TargetToBf(UniqueID(GR_Pack_Target[0]),false);
		break;
		case	SECTRG1MOBBF:
			GR_Pack_Target[0]=GR_Pack_Target[2];
			rv=Node_Data.TargetToBf(UniqueID(GR_Pack_Target[0]),true);
		break;
		case	SECTRG2DETBF:
			GR_Pack_Target[0]=GR_Pack_Target[3];
			rv=Node_Data.TargetToBf(UniqueID(GR_Pack_Target[0]),false);
		break;
		case	SECTRG2MOBBF:
			GR_Pack_Target[0]=GR_Pack_Target[3];
			rv=Node_Data.TargetToBf(UniqueID(GR_Pack_Target[0]),true);
		break;
		case	SECTRG3DETBF:
			GR_Pack_Target[0]=GR_Pack_Target[4];
			rv=Node_Data.TargetToBf(UniqueID(GR_Pack_Target[0]),false);
		break;
		case	SECTRG3MOBBF:
			GR_Pack_Target[0]=GR_Pack_Target[4];
			rv=Node_Data.TargetToBf(UniqueID(GR_Pack_Target[0]),true);
		break;
		case	SECTRG4DETBF:
			GR_Pack_Target[0]=GR_Pack_Target[5];
			rv=Node_Data.TargetToBf(UniqueID(GR_Pack_Target[0]),false);
		break;
		case	SECTRG4MOBBF:
			GR_Pack_Target[0]=GR_Pack_Target[5];
			rv=Node_Data.TargetToBf(UniqueID(GR_Pack_Target[0]),true);
		break;
		case	ENDPLAYTARGBF:
		{}
		}
		if (nextbftype==ENDPLAYTARGBF)
		{
			if (Todays_Packages[0].packagestatus==Profile::PS_SPARE)
				nextbftype=SCRAMBF;
			else
				nextbftype=PACKPLAYERBF;
		}
		else
			nextbftype++;
		return rv;
	}
	break;
	case	SCRAMBF:
	{
		FileNum rv=FIL_NULL;
		switch (nextbftype)
		{
		case SCRAMBF:
		{
		}
		break;
		case	SQ0TODETBF:
		case	SQ1TODETBF:
		case	SQ2TODETBF:
		case	SQ3TODETBF:
		case	SQ4TODETBF:
		case	SQ5TODETBF:
		case	SQ6TODETBF:
		case	SQ7TODETBF:
		case	SQ8TODETBF:
		case	SQ9TODETBF:
		case	SQ10TODETBF:
		case	SQ11TODETBF:
		case	SQ12TODETBF:
		{
			Squadron* sq=Node_Data[SquadNum(nextbftype-SQ0TODETBF)];
			if (sq)
			{
				GR_Pack_Target[0]=sq->homeairfield;
				rv=Node_Data.TargetToBf(sq->homeairfield);
			}
		}
		break;
		case LOADSCRAMBF:
		{	
			GR_OkToQuit3DNow=0x1000000*100;
#if defined(BOB_LINUX)
			{ extern int bob_qm_scramble_loaded; bob_qm_scramble_loaded=1; }
#endif
			int glind=0;
			if (getenv("BOB_TRACE_QMSPAWN")) for(int s=0;s<2;s++) for(int w=0;w<8;w++) for(int g=0;g<4;g++) { QuickFields& L=CSQuick1::quickdef.line[s][w][g]; if (L.flights||L.actype||L.duty) fprintf(stderr,"[qmline] s=%d w=%d g=%d actype=%d flights=%d skill=%d alt=%d duty=0x%x zero=%d\n",s,w,g,(int)L.actype,(int)L.flights,(int)L.skill,(int)L.alt,(unsigned)L.duty,(int)L.AllowZero()); }
			for(int s=0;s<2;s++)
				for(int w=0;w<8;w++)
					for(int g=0;g<3;g++)
#if defined(BOB_LINUX)
					if (glind < 8)
#endif
						if(CSQuick1::quickdef.line[s][w][g].flights || CSQuick1::quickdef.line[s][w][g].AllowZero())
						{
							GR_Scram_Alt[glind]=CSQuick1::quickdef.line[s][w][g].alt;

							int	acperflight=CSQuick1::quickdef.line[s][w][g].ACPerFlight();




							GR_Scram_AC[glind]=CSQuick1::quickdef.line[s][w][g].flights*acperflight;
							GR_Scram_Skill[glind]=CSQuick1::quickdef.line[s][w][g].skill;
#if defined(BOB_LINUX)
							{
								const char* v = getenv("BOB_QM_SKILL");
								if (v) GR_Scram_Skill[glind] = atoi(v);
							}
#endif
							GR_Scram_Squad[glind]=CSQuick1::quickdef.line[s][w][g].actype;
							glind++;
						}
						else
							GR_Scram_AC[glind]=0;
			for (int sq=0;sq<=PT_GER_NONFLY;sq++)
				GR_Pack_Sq_Used[sq]=0;

			GR_Pack_Target[0]=CSQuick1::quickdef.target;
			for (int c=0;c<16;c++)
				if (CSQuick1::quickdef.targets[c/4][c%4]==CSQuick1::quickdef.target)
					GR_PackTrgNum=c;
			if (CSQuick1::quickdef.plside)
				rv= (FileNum)CSQuick1::quickdef.altmissnum;
			else
				rv= (FileNum)CSQuick1::quickdef.currmissnum;
#if defined(BOB_LINUX)
			if (getenv("BOB_TRACE_BFIELD"))
			{
				fprintf(stderr,"[bfield] LOADSCRAMBF: plside=%d currmissnum=%d altmissnum=%d target=%d -> rv=%d\n",
					(int)CSQuick1::quickdef.plside,(int)CSQuick1::quickdef.currmissnum,
					(int)CSQuick1::quickdef.altmissnum,(int)CSQuick1::quickdef.target,(int)rv);
				fflush(stderr);
			}
#endif
#ifdef	_ALERTFUDGE_
	Trans_Obj.alertfudge = ConvertPtrUID(CSQuick1::quickdef.target);
#endif
		}
		break;
		case  ENDSCRAMBF:
		{
			if (Manual_Pilot.ControlledAC2)
			{
				Diary::RaidGroup*	rptr = Squad_Diary.GetRaidGroup(Manual_Pilot.ControlledAC2->ai.diaryptr);
				Diary::Intercept*	iptr = Squad_Diary.GetFirstIntercept(rptr);
				if (iptr)
					Squad_Diary.UpdateIntercept(iptr,Manual_Pilot.ControlledAC2,iptr->takeofftime);
			}
		}
		break;
		}
		if (nextbftype==ENDSCRAMBF)
			nextbftype=PACKPLAYERBF;
		else
			nextbftype++;
		return rv;
	}
	break;
	case	CONVOYBF:
	if (Todays_Packages[0].packagestatus==Profile::PS_SPARE)
	{
		nextbftype=PLAYROUTEBF;
		return FIL_NULL;
	}
	else
	{
		int convnum=(nextbftype-CONVOYBF);
		TargetConvoy* convoy=Node_Data.convoylist+convnum;
		FileNum rv=FIL_NULL;
#if BOB_LINUX
		if (getenv("BOB_TRACE_CONVOY"))
			fprintf(stderr,"[convoy] convnum=%d convoylist=%p convoy=%p uid=%d (UID_NULL=%d) pkgstatus[0]=%d\n",
				convnum,(void*)Node_Data.convoylist,(void*)convoy,(int)convoy->uid,(int)UID_NULL,
				(int)Todays_Packages[0].packagestatus);
#endif
		if (convoy->uid==UID_NULL)
			nextbftype=PLAYROUTEBF;
		else
		{
			nextbftype = BattlefieldType(nextbftype+1);
			if (convoy->wpnum!=-1)
			{
				GR_redstrength=convoy->truestatus;
				GR_ItemInfoOverride=convoy->uid;
				GR_ItemWpOverride=convoy->wpnum;
				GR_ItemXOverride=convoy->X;
				GR_ItemZOverride=convoy->Z;
				rv=convoy->detailbattlefield;
			}

		}
		return rv;
	}

	case	PACKPLAYERBF:
	{	
		switch (nextbftype)
		{
		case PACKPLAYERBF:
		{
			GR_PackNum=-1;
			GR_PackFilNum=0; 
#if defined(BOB_LINUX)
			if (getenv("BOB_TRACE_PACKS"))
			{
				fprintf(stderr,"[packs] 3-D load: wpsused:");
				for (int p=0;p<Profile::MAX_PACKS;p++)
					if (Todays_Packages[p].wpsused) fprintf(stderr," %d(st%d)",p,(int)Todays_Packages[p].packagestatus);
				fprintf(stderr,"\n"); fflush(stderr);
			}
#endif

		}
		case PACKNEXTPACKBF:
		{
			int packnum=GR_PackNum+1;
			while (packnum<Profile::MAX_PACKS && Todays_Packages[packnum].wpsused==0)
				packnum++;
			GR_PackNum=packnum;
			if (packnum<Profile::MAX_PACKS)
				if (Todays_Packages[packnum].attackmethod<Profile::AM_LWPACKS)
					if (GR_REDSKILLCONFIG>=2)
						GR_GlobalSkillMin = 3*(GR_REDSKILLCONFIG-2);
					else
						GR_GlobalSkillMax = SKILL_HERO-(2-GR_REDSKILLCONFIG)*2;
				else
					if (GR_BLUESKILLCONFIG>=2)
						GR_GlobalSkillMin = 3*(GR_BLUESKILLCONFIG-2);
					else
						GR_GlobalSkillMax = SKILL_HERO-(2-GR_BLUESKILLCONFIG)*2;
			if (packnum==Profile::MAX_PACKS)
				nextbftype=FINISHBF;
			else
				nextbftype=PACKTRGRESETBF;
		}
		return FIL_NULL;
		case PACKTRGRESETBF:
		{
			GR_OkToQuit3DNow=MMC.earliestquit3dtimecs;
			GR_PackTrgNum=0;
			nextbftype++;
		}
		case PACKTRGDETBF:
		{
			UniqueID t=Todays_Packages[GR_PackNum].packagetarget[GR_PackTrgNum];
			if (t==UID_NULL)
			{
				nextbftype++;
				return FIL_NULL;
			}
			else
			{
				GR_PackTrgNum++;
				return Node_Data.TargetToBf(t,false);
			}
		}
		case PACKTORESETBF:		 
		{
			GR_PackTrgNum=0;
			nextbftype++;
		}
		case PACKTODETBF:
		{
			SquadNum sq=SquadNum(Todays_Packages[GR_PackNum][GR_PackTrgNum].squadnum);
			UniqueID t=Node_Data[sq].homeairfield;
			GR_PackTrgNum++;
			if (GR_PackTrgNum==Todays_Packages[GR_PackNum].squadlist)
				nextbftype++;
			return Node_Data.TargetToBf(t,false);
		}
		case  PACKACBF:
		{

			Todays_Packages[GR_PackNum].SetTargetUIDs(true);
			Todays_Packages[GR_PackNum].SetTargetGlobrefs(true);
			for (int i=0;i<10;i++)
				SetLoc(SGR_Pack_Target+i,Todays_Packages.Reorder(UniqueID(GetLoc(SGR_Pack_Target+i))));
			WipeGlobrefPackVars();
			nextbftype++;
			return FileNum(FIL_RUNTIMEPACK0+GR_PackFilNum++);
		}
		}
		return FIL_NULL;
	}
	}
	return(FIL_NULL);
}

Bool	Persons2::LaunchConvoy(FileNum bfield,SWord size)


{
	Bool	repeatuid,retval = FALSE;
	return (retval);
}

void	Persons2::LaunchTankConvoy ()
{
}

void	Persons2::LaunchTruckConvoyTest ()
{

}

Bool	Persons2::LaunchTruckConvoy ()
{
	Bool	retval = FALSE;
	return (retval);

}

void	Persons2::TankEndMission()
{
}

Bool	Persons2::lowlevel_squadron(int snequ)
{
		return(FALSE);
}


void	Persons4::PleaseWarnUser(char* msg,char* title)
{
}

struct	Post3DInfo
{
	Coords3D	position;
	UWord		waypoint;
	UWord		fuelkilos;
	UniqueID	unfriendly;
	UWord		movecode;

	Post3DInfo()	{waypoint=0xffff;}
	void		Set(AirStrucPtr a);
#ifdef	PACKAGE_INCLUDED
	int			Get(info_airgrp* a,Profile& pk,int sqnum,UniqueID route);
#endif
	static		Post3DInfo*	New();
	void		Delete();

};
	enum	{MAX_SAGINVALIDATES=256};
	Post3DInfo* Persons3::post3dinfo=NULL;

void		Post3DInfo::Set(AirStrucPtr a)
{
	position=a->World;
	WayPointPtr w=a->waypoint;
	int c=1000;
	if (w)
		for (c=-1;w;c++)
			w=w->prev;
	waypoint=c;
	fuelkilos=(a->fly.fuel_content[0]+a->fly.fuel_content[1]+a->fly.fuel_content[2]+a->fly.fuel_content[3])/100000;
	if (a->fly.expandedsag)
		movecode=a->fly.expandedsag->movecode;
	else
		movecode=a->movecode;
	ItemPtr	u=NULL;
	if (a->ai.unfriendly)
		u=a->ai.unfriendly;
	else
		if (a->fly.expandedsag && a->fly.expandedsag->ai.unfriendly)
			u=a->fly.expandedsag->ai.unfriendly;
	if (u && u->Status.size<AIRSTRUCSIZE)
		u=NULL;
	if (u && AirStrucPtr(u)->fly.expandedsag && AirStrucPtr(u)->fly.numinsag==0)
		u=AirStrucPtr(u)->fly.expandedsag;
	if (u)
		unfriendly=u->uniqueID.count;
	else
		unfriendly=UID_NULL;




}
int		Post3DInfo::Get(info_airgrp* a,Profile& pack,int sqnum,UniqueID route)
{
	if (waypoint==0xffff)
		return 0;
	Profile::Squad* sq=&pack[sqnum];
	int rv=sq->numacleft;
	a->knownposition=
		a->World=
			position;
	a->position.MakeAbsWorldPos(a->World.Y);
	a->position[0][0]=a->World.X;
	a->position[0][2]=a->World.Z;

	bool	passedip=false;
	for (int c=waypoint;c;c--)
	{
		info_waypoint* w=Persons2::ConvertPtrUID(route);
		if (w->nextwp == UID_Null)
			break;
		else
		{
			route=w->nextwp;
			if (w->uid.Evaluate()==-SGR_WPP_Egress)
				passedip=true;
		}
	}
	a->movecode=movecode;
	switch (movecode)
	{
	case	AUTOSAG_WAITTAKEOFF:	sq->status=Profile::PS_PLANNED;		return 0;	
	case	AUTOSAG_TAKEOFF:		sq->status=Profile::PS_TAKINGOFF;	return 0;
	case	AUTOSAG_FOLLOWWP:
	case	AUTOSAG_FOLLOWWPHOME:
		if (passedip)				sq->status=Profile::PS_OUTGOING;
		else						sq->status=Profile::PS_INCOMING;	break;
	case	AUTOSAG_LANDING:		sq->status=Profile::PS_LANDING;		break;
	case	AUTOSAG_REFUELLING:		sq->status=Profile::PS_REFUELLING;	break;
	case	AUTOSAG_PRECOMBAT:		sq->status=Profile::PS_ENEMYSIGHTED;break;
	case	AUTOSAG_COMBAT:			sq->status=Profile::PS_ENEMYSIGHTED;break;
	case	AUTOSAG_COMBATCIRCLES:	sq->status=Profile::PS_ENEMYSIGHTED;break;
	case	AUTOSAG_POSTCOMBAT:		sq->status=Profile::PS_ENEMYSIGHTED;break;
	case	AUTOSAG_BOMBAPPROACH:	sq->status=Profile::PS_TARGETAREA;	break;
	case	AUTOSAG_BOMB:			sq->status=Profile::PS_TARGETAREA;	break;

	case	AUTOSAG_DEATHGLIDE:
	case	AUTOSAG_DESTROYED:		
	{
		pack.SquadComplete(sqnum);
		if (sq->numacleft>0)
		{
			int	numacleft = sq->numacleft;

			MMC.thisweekreview.Note(sq->Squadron().AcType(),PeriodReview::DESTROY,numacleft / 2);

			numacleft -= (numacleft / 2);

			sq->numacditched+=sq->numacleft;
			sq->numacrecoveredmed+=numacleft/2;

			MMC.thisweekreview.Note(sq->Squadron().AcType(),PeriodReview::DAMAGE,numacleft / 2);

			numacleft -= (numacleft / 2);

			sq->numacrecoveredbad+=numacleft;
			
			MMC.thisweekreview.Note(sq->Squadron().AcType(),PeriodReview::DESTROY,numacleft);

			sq->numpilotslost+=numacleft;
			rv=- (int)sq->numacleft;
			sq->numacleft=0;
		}
	}
	break;

	case	AUTOSAG_LAST:			sq->status=Profile::PS_COMPLETE;	break;




	default: INT3;
	}
	a->wpref=route;
	a->target=unfriendly;
	sq->fuelleft=fuelkilos*100000;	
	return rv;	
}

Post3DInfo*	Post3DInfo::New()
{
	return	new Post3DInfo[MAX_SAGINVALIDATES];
}
void		Post3DInfo::Delete()
{
	delete	[]	this;
}

void	Persons3::SaveAircraftPositions(Inst3d* inst3d)
{
	if (post3dinfo)
		post3dinfo->Delete();
	FormationItemPtr m;
	GR_TakeOffTime=inst3d->timeofday/100;
	post3dinfo=post3dinfo->New();
	{for (int i=SagBAND,j=0;i<SagBANDEND;i++,j++)
		if ((m=ConvertPtrUID(UniqueID(i)))!=NULL)
		{
			AirStrucPtr a=*m;
			post3dinfo[j].Set(a);
	}	}
	{for (int i=BritBoatBAND;i<PowerStationBAND;i++)
		if ((m=ConvertPtrUID(UniqueID(i)))!=NULL)
		{
			UniqueID u=UniqueID(i);
			if (m->SGT)
				u=m->SGT;
			TargetConvoy* convoy=Node_Data[u];
			if (convoy)
			{
				if (m->leader==NULL)
				{
					convoy->X=m->World.X;
					convoy->Z=m->World.Z;
					WayPointPtr w=m->waypoint;
					int c=100;
					if (w)
						for (c=-1;w;c++)
							w=w->prev;
					convoy->wpnum=c;
				}
				if (m->Status.deadtime)
					if (convoy->truestatus<100)
					{
						convoy->truestatus+=13-convoy->truestatus/8;
					}
				convoy->knownstatus=convoy->truestatus;
			}
	}	}
	Dead_Stream.SetWorldDead(inst3d->world);
}
void	Persons3::RestoreAircraftPositions()
{
	if (post3dinfo)
	{	UniqueID instuid;
		Profile::Squad* sq;
		MMC.currtime=GR_TakeOffTime;
		for (int p=0;p<Profile::MAX_PACKS;p++)
		{
			int s=0,smax=Todays_Packages[p].squadlist;
			for (;s<smax;s++)
			{
				if ((instuid=Todays_Packages[p][s].instance)!=UID_NULL)
					if (post3dinfo[instuid-SagBAND].Get(ConvertPtrUID(instuid),Todays_Packages[p],s,Todays_Packages[p].route)<0)
					{
						Todays_Packages.ChangeMessagesUID(Todays_Packages[p][s].instance,UID_BIT14+((p)<<5)+Todays_Packages[p].GetRaidIndFromSquadEntry(s));
					}

			}
			if (smax)
			{
				Todays_Packages[p].ApplyDiaryLosses();
				Todays_Packages[p].FixPackageStatus();
			}
			else
				assert(Todays_Packages[p].packagestatus==Profile::PS_SPARE);
		}
		post3dinfo->Delete();
		post3dinfo=NULL;
	}
	Node_Data.CheckDamage(Dead_Stream);
}

void	Persons2::SetUpDiary()
{

	Squad_Diary.EmptyDiary();
	Squad_Diary.CreateQuickEntry(GR_Scram_Alt,GR_Scram_AC,GR_Scram_Squad,0,CSQuick1::quickdef.target);
}

#if defined(BOB_LINUX)
int bdg_quick_takeoff_field() { return CSQuick1::currquickmiss == 0 ? int(CSQuick1::quickdef.target) : 0; }
#endif

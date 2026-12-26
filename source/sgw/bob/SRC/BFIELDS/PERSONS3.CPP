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
	#include	"MYERROR.H"						   
	#include	"WORLDINC.H"
	#include	"BFNUMBER.H"
	#include	"BFCOMMON.H"
	#include	"BFNUMBER.H"
	#include	"3DCODE.H"
	#include	"FLYINIT.H"
	#include	"VIEWSEL.H"
	#include	"COMMS.H"
	#include	"REPLAY.H"
	#include	"3DCOM.H"
#if defined(BOB_LINUX)
#include <execinfo.h>
#endif
#include	"MODEL.H"
#include "AI.H"
#include "CONTLIST.H"
#include	"GLOBREFS.H"	
#include "NODEBOB.H"
#include	"SQDDIARY.H"
#include	"WINMOVE.H"

	extern	ULong	GR_Pack_Sq_Used[PT_GER_NONFLY+1];

#define EvalOrDefault(field,type,expr,defaultv)				\
		{													\
			int v1;											\
			if ((v1=I.expr.Evaluate())==ENABLE_COMPLEX_VAL)	\
				field=defaultv;								\
			else			   								\
				field=type(v1);								\
		}
#define FormOrDefault(field,type,expr,defaultv)				\
		{													\
			int v1;											\
			if ((v1=I.expr.Evaluate(estformpos))==ENABLE_COMPLEX_VAL)	\
				field=defaultv;								\
			else			   								\
				field=type(v1);								\
		}


CON	Persons3::Persons3(WorldStuff* world,ViewPoint* vp,Inst3d* inst):
	Persons2(world,vp)
{
	inst3d=inst;
	gotgrpnum=1;
	baseSAGshape=ShapeNum(SAG00-1);
	pilotedaircraft=NULL;
	int i; for (i=0;i<PT_VEHICLES;	i++)
		instancesSAG[i]=instancesAC[i]=formationleaderflights[i]=0;
	GR_lastroutefirstwaypoint=NULL;
}


Persons3::SagExpansionCounter		Persons3::sagexpcounts[PT_VEHICLES]=
{
		{1, METRES10KM},
		{1, METRES10KM},
		{1, METRES10KM},
		{1, METRES10KM},
		{1, METRES10KM},
		{1, METRES10KM},
		{1, METRES10KM},
		{1, METRES10KM},
		{1, METRES10KM},
		{1, METRES5000}
	
};
int  Persons3::SagExpansionCounter::highdemandrange;
int  Persons3::SagExpansionCounter::totalexpanded;	

inline void	ModifyPosn(Coords3D& c,int range,ANGLES h,ANGLES p)
{
 		SWord	sin_theta,cos_theta;
		SWord	sin_hdg, cos_hdg;

		Math_Lib.high_sin_cos (p,sin_theta,cos_theta);

		int vely = MULSHSIN(range,sin_theta,ANGLES_SHIFT);

		int velhori = MULSHSIN(range,cos_theta,ANGLES_SHIFT);


		Math_Lib.high_sin_cos (h, sin_hdg, cos_hdg);
		int velx =  MULSHSIN(velhori,sin_hdg,ANGLES_SHIFT);
		int velz =   MULSHSIN(velhori,cos_hdg,ANGLES_SHIFT);
		c.X+=velx;
		c.Y+=vely;
		c.Z+=velz;


}

inline ANGLES GetTakeOffOffset(AirStrucPtr currac,Coords3D& startpos,Coords3D& run0)
{
	int position=currac->position();
	Coords3D	posn1,posn2;
	if (!currac->GetTakeOffPos(UniqueID(RunwayEBAND),posn1))
	{
		run0=currac->ai.homebase->World;
		run0.Y=METRES1000;
		startpos.Z=startpos.Y=0;
		startpos.X=-METRES30*position;
		return ANGLES_0Deg;			
	}
	else
	{
		ANGLES h,p;
		SLong range,range2;
		startpos.X=startpos.Y=startpos.Z=0;
		currac->GetTakeOffPos(UniqueID(RunwaySBAND),run0);

		if (position>=2)
		{
			{
				startpos.X=startpos.Y=0;
				startpos.Z=-position*METRES30;
			}
		}
		Math_Lib.Intercept(posn1.X-run0.X,posn1.Y-run0.Y,posn1.Z-run0.Z,range,h,p);
		if (position&1)
		{
			ModifyPosn(startpos,METRES20,h-ANGLES_90Deg,ANGLES_0Deg);
		}
		return h;
	}
}

UniqueID	Persons3::Make3dAC(PlaneTypeSelect type)
{
	AirStruc*	currac=new AirStruc;
	UniqueID rv;
	currac->uniqueID.count=
		rv=
			assignuid(RealAcBAND);
	Persons3::Reset3dAC(currac,type);
	SHAPE.SetAnimData(currac);
	Manual_Pilot.InitManualPilotSub(currac);
	logUID(currac);
	currac->AddToList();
	return rv;
}

#if defined(BOB_LINUX)
extern "C" __attribute__((noinline,used)) void bob_watch_here(unsigned char* addr, int mask)
{ asm volatile("" :: "r"(addr), "r"(mask) : "memory"); }
#else
static void bob_watch_here(unsigned char*, int) {}
#endif

void	Persons3::Reset3dAC(AirStruc*	currac,PlaneTypeSelect type)
{
	currac->classtype=Plane_Type_Translate[type][0];
	currac->shape=currac->classtype->visible;
	currac->follower=
		currac->fly.nextflight=NULL;
	currac->leader=
		currac->fly.leadflight=NULL;
	currac->formpos=FormationIndexMIN;
	currac->ai.unfriendly=NULL;
	currac->ai.attacker=NULL;
	currac->ai.homebase=NULL;

	for(int n = 0; n < 4; n++)
		currac->ai.spottedunfriendly[n] = NULL;

	currac->duty=PACK_AM_ESCORT;
	currac->ai.submethod=currac->ai.SM_ANYA2A;
	currac->fly.numinsag=0;
	currac->fly.expandedsag=NULL;

	currac->sentexpanded=FALSE;
	currac->sentcontracted=FALSE;

	if (type<PT_GER_FLYABLE)
		currac->nationality=NAT_RED;
	else
		currac->nationality=NAT_BLUE;
	currac->waypoint=NULL;
	currac->information = IF_OUT_POS;
	currac->vel_=0;
	currac->vel_x =0;					
	currac->vel_y =0;					
	currac->vel_z =0;
	currac->fly.cpitch = ANGLES_0Deg;		
	currac->fly.aileron = 0;						
	currac->fly.elevator = 0;					
	currac->fly.rudder = 0;						
	currac->weap.ShootDelay=0;
	currac->fly.callname=0;
	currac->fly.callnum=0;
	currac->ai.pilotnum=0;
	currac->roll=
		currac->hdg=
			currac->pitch=
				ANGLES_0Deg;
  	currac->fly.rpm = currac->classtype->maxrpm;
	currac->fly.thrustpercent = 0;
	for(SWord i = 0; i < 4; i++)
			currac->fly.fuel_content[i] = currac->classtype->fueltankcap[i] * 1000;

	currac->ai.manoeuvre=MANOEUVRE_SELECT;
	currac->manoeuvretime=0;
	currac->ai.ManStep=PHASE0;
	currac->slowdownleader=FALSE;
	currac->information=IF_OUT_POS;

	currac->CommsOwner=UID_NULL;
	currac->movecode=AUTO_SPAREAC;
	currac->ai.morale=MORALE_MEDIUM;
	currac->ai.radiosilent=FALSE;
	currac->ai.elementtactics = LOOSEDEUCE;
	currac->ai.squadrontactics = LOOSEDEUCE;
	currac->ai.flighttactics = LOOSEDEUCE;
	currac->ai.firsttactic     = TACTIC_NULL;

	currac->ai.combatskill=SKILL_MAX;
	currac->ai.eventlog=NULL;
	currac->ai.beenseen = FALSE;
	currac->World.X=0;
	currac->World.Y=0;
	currac->World.Z=0;
	currac->Status.deadtime = 0;
	currac->Status.deaded = FALSE;
}

#if BOB_LINUX
extern "C" int bob_mpqs_lone_seats(int);
#endif

#if defined(BOB_LINUX)
int bob_qm_scramble_loaded=0;
#endif
#if defined(BOB_LINUX)
static unsigned bob_qmspawn_lastrv=0;
#endif
#if defined(BOB_LINUX)
static void bob_hist_vector()
{
	const char* e=getenv("BOB_HIST_VECTOR");
	if (e && atoi(e)==0) return;
	const bool tr=getenv("BOB_TRACE_VEC")!=NULL;
	WayPointPtr done[32]; int ndone=0;
	for (AirStrucPtr r=(AirStrucPtr)mobileitem::GetACList(); r; r=*r->nextmobile)
	{
		if (r->nationality!=NAT_RAF || r->Leader()!=NULL || r->duty>=8 && r->duty<16) continue;
		WayPointPtr w0=r->waypoint;
		if (!w0 || w0->target!=NULL || !w0->next) continue;
		bool seen=false;
		for (int i=0;i<ndone;i++) if (done[i]==w0) seen=true;
		if (seen || ndone>=32) continue;
		done[ndone++]=w0;
		AirStrucPtr bm=NULL; double bd=1e30;
		for (AirStrucPtr a=(AirStrucPtr)mobileitem::GetACList(); a; a=*a->nextmobile)
		{
			if (a->nationality==NAT_RAF || a->Leader()!=NULL || !(a->duty>=8 && a->duty<16) || !a->waypoint) continue;
			double dx=(double)a->World.X-r->World.X, dz=(double)a->World.Z-r->World.Z, d=dx*dx+dz*dz;
			if (d<bd) { bd=d; bm=a; }
		}
		if (!bm) continue;
		COORDS3D dest=*bm->FindDesPos();
		double bx=bm->World.X, bz=bm->World.Z, ux=dest.X-bx, uz=dest.Z-bz;
		double dl=sqrt(ux*ux+uz*uz);
		double vb=(double)bm->vel_/100.0;
		if (dl<1.0 || vb<1000.0) continue;
		ux/=dl; uz/=dl;
		const double vf=14000.0;
		double px=(double)r->World.X-bx, pz=(double)r->World.Z-bz;
		double a2=vb*vb-vf*vf, pu=px*ux+pz*uz, pp=px*px+pz*pz;
		double t=-1;
		double disc=(vb*pu)*(vb*pu)-a2*pp;
		if (disc>=0)
		{
			double s=sqrt(disc);
			double t1=(vb*pu-s)/a2, t2=(vb*pu+s)/a2;
			t=(t1>0 && (t2<=0 || t1<t2))?t1:t2;
		}
		if (t<=0) t=sqrt(pp)/vf;
		double tmax=dl/vb-5.0; if (tmax<1.0) tmax=1.0;
		if (t>tmax) t=tmax;
		const long ox=w0->World.X, oy=w0->World.Y, oz=w0->World.Z, oeta=w0->ETA;
		w0->World.X=(SLong)(bx+ux*vb*t);
		w0->World.Z=(SLong)(bz+uz*vb*t);
		w0->World.Y=bm->World.Y+60000;
		w0->ETA=oeta+(SLong)(t*100.0)-1000;
		WayPointPtr w1=w0->next;
		long w1t=0;
		if (w1->target!=NULL && bm->waypoint->target!=NULL)
		{	w1->target=bm->waypoint->target; w1t=(long)bm->waypoint->target->uniqueID.count; }
		if (tr)
			fprintf(stderr,"[hvec] flight=%x wp0 (%ld,%ld,%ld) -> (%ld,%ld,%ld) t=%.1fs raid=%x at (%ld,%ld) vb=%.0f m/s dist-now=%.0f m; patrol target -> %x\n",
				(unsigned)r->uniqueID.count,ox,oy,oz,(long)w0->World.X,(long)w0->World.Y,(long)w0->World.Z,t,(unsigned)bm->uniqueID.count,
				(long)bx,(long)bz,vb/100.0,sqrt(pp)/100.0,(unsigned)w1t);
	}
}
#endif
#if defined(BOB_LINUX)
static int bob_mpx_sq[MAXPLAYERS], bob_mpx_pos[MAXPLAYERS];
static AirStrucPtr bob_mpx_ac[MAXPLAYERS];
static bool bob_mpx_on = false;
static void bob_mpx_init(void)
{
	bob_mpx_on = _DPlay.Implemented && _DPlay.GameType == DPlay::COMMSCAMPAIGN && !_Replay.Playback && !getenv("BOB_MP_EXPANDALL_OLD");
	for (int n = 0; n < MAXPLAYERS; n++) {
		bob_mpx_ac[n] = NULL; bob_mpx_sq[n] = -1; bob_mpx_pos[n] = -1;
		if (!bob_mpx_on || !DPlay::H2H_Player[n].dpid || DPlay::H2H_Player[n].status == DPlay::CPS_NONE) continue;
		if (BobH2HSq(DPlay::H2H_Player[n]) < 0 || DPlay::H2H_Player[n].position < 0) continue;
		bob_mpx_sq[n] = BobH2HSq(DPlay::H2H_Player[n]); bob_mpx_pos[n] = DPlay::H2H_Player[n].position;
	}
}
static void bob_mpx_match(int v1, bool isSGT, int realformac, AirStrucPtr currac)
{
	if (!bob_mpx_on) return;
	for (int n = 0; n < MAXPLAYERS; n++) {
		if (bob_mpx_sq[n] < 0 || v1 != bob_mpx_sq[n]) continue;
		if (isSGT) { if (realformac <= bob_mpx_pos[n]) bob_mpx_pos[n] -= realformac; else if (!bob_mpx_ac[n]) bob_mpx_ac[n] = currac; }
		else { bob_mpx_pos[n]--; if (bob_mpx_pos[n] == -1) bob_mpx_ac[n] = currac; }
	}
}
static void bob_mpx_scatter(AirStrucPtr sag)
{
	if (sag->fly.expandedsag && sag->fly.expandedsag->movecode == AUTO_COMBAT)
		for (AirStrucPtr ld = sag->fly.expandedsag; ld; ld = ld->fly.nextflight)
			for (AirStrucPtr ac = ld; ac; ac = ac->Follower())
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
}
#endif
void	Persons3::make_airgrp(info_airgrp& I)
{

	if (justscanning)
	{
		if (I.uid.Evaluate()>=0)
			 UsedFixedUID=TRUE;
		return;
	}
	UByte		cols[COLS_ALL]={0};
	AirStruc	*firstac=NULL;
	AirStruc	*flleadac=NULL;
	AirStruc	*fllastac=NULL;

	Squadron*	squadrec=NULL;
	int v1;
	if ((v1=I.type.Evaluate())!=ENABLE_COMPLEX_VAL)
			squadrec=Node_Data[SquadNum(v1)];

#if defined(BOB_LINUX)
	if (v1!=ENABLE_COMPLEX_VAL && v1>=(int)SQ_MAX)
	{ if (getenv("BOB_TRACE_QMSPAWN")) fprintf(stderr,"[qmspawn] SKIPPED group type=%d (>=SQ_MAX) inform=%d uid=%d\n",v1,(int)I.inform.Evaluate(),(int)I.uid.Evaluate()); return; }
#endif

	FormationIndex estformpos=FormationIndexMIN;
	int wingac=I.inwing.Evaluate();
	int	formac=ENABLE_COMPLEX_VAL;
	{
		formac=I.inform.Evaluate();
#if BOB_LINUX
		if (formac != ENABLE_COMPLEX_VAL && formac >= 1) { int seats = bob_mpqs_lone_seats(I.type.Evaluate()); if (seats > formac) formac = seats; }
#endif
	}
	if (wingac==ENABLE_COMPLEX_VAL)
	{
		int	formation=I.form.Evaluate();
		assert(formation!=ENABLE_COMPLEX_VAL && formac !=ENABLE_COMPLEX_VAL);
		formation=(formation&FORMTYPE_WING)>>FORMTYPE_WING_SH;
		int entries=Aircraft_Formations [formation]->GetPerFl(formac);
		wingac=entries;
	}

	int	realformac=formac;

	TakeOffState	takeoffstate=TOS_SIMPLE;
	if (I.movecode.Evaluate()!=ENABLE_COMPLEX_VAL
		&&	(	I.movecode.Evaluate()==AUTO_TAKEOFF
			||	I.movecode.Evaluate()==AUTOSAG_TAKEOFF
			||	I.movecode.Evaluate()==AUTOSAG_WAITTAKEOFF
			||	I.movecode.Evaluate()==AUTO_TRAININGTAKEOFF
		)	)
		takeoffstate=TOS_TAKINGOFF;
	else
		takeoffstate=TOS_INAIR;

	UWord	damagetable[QMD_TOTAL_ALL_LOCATIONS];
	{
		int i; for (i=0;i<QMD_TOTAL_ALL_LOCATIONS;i++)
			damagetable[i]=0xffff;

		int	maxind=0;
		if (I.damage.Evaluate()!=ENABLE_COMPLEX_VAL)
			maxind=1;
		if (I.damage.complex && I.damage.complex->type==Expr::EXPR_FORM)
			maxind=I.damage.Arguments();
		for (int index=0;index<maxind;index++)
		{
			int loc=I.damage.Evaluate(index);
			int location=loc&QMD_LOCATIONS_MASK;
			loc=loc-location;
			if (location==0)
			do{
				location=Math_Lib.rnd(QMD_TOTAL_DAMAGE_LOCATIONS);
			}while (damagetable[location]!=0xffff);
			if (location<QMD_TOTAL_DAMAGE_LOCATIONS && (loc&QMD_RANDOMLEVEL))
				if (loc==QMD_RANDOMLEVEL)
					location=Math_Lib.rnd()&QMD_DEAD;
				else
					location=Math_Lib.rnd(256)<<QMD_LOCSHIFT;
			damagetable[location]=loc>>QMD_LOCSHIFT;
		}
	}


	int	inwingcount=wingac;

	if (!formac)
	{
		gotgrpnum=-1;

	}
	else
	{
		do
		{

			int v1,v2,v3;
			AirStruc*	currac=new AirStruc;


			currac->follower=
				currac->fly.nextflight=NULL;
			if ((v1=I.nat.Evaluate(estformpos))==ENABLE_COMPLEX_VAL)
				currac->nationality=NAT_RED;
			else
				currac->nationality=Nationality(v1);

			if (	(v1=I.uid.Evaluate(estformpos))<0)
			{
				if ((v2=I.band.Evaluate(estformpos))==ENABLE_COMPLEX_VAL)
					currac->uniqueID.count=assignuid(RealAcBAND);
				else
					currac->uniqueID.count=assignuid((UniqueIDBand)v2);
				currac->fly.pModel->FrameCount = currac->uniqueID.count;
			}
			else
				if (ConvertPtrUID(UniqueID(v1)))
					currac->uniqueID.count=assignuid(getbandfromUID(UniqueID(v1)));
				else
					currac->uniqueID.count=UniqueID(v1);

			bool	isSGT=false;
			if (currac->uniqueID.count<RealAcBAND)
				isSGT=true;
			
			if ((v1=I.homebase.Evaluate(estformpos))==ENABLE_COMPLEX_VAL)
			{
				if (firstac && firstac!=currac)
					currac->ai.homebase=firstac->ai.homebase;
				else
					if (squadrec)
						setpointer((ItemBase**)&currac->ai.homebase,squadrec->homeairfield);
					else
						INT3;
			}
			else
				setpointer((ItemBase**)&currac->ai.homebase,UniqueID(v1));

#if defined(BOB_LINUX)
			if((currac->ai.homebase) && (currac->ai.homebase != (ItemBasePtr)-1) && (currac->ai.homebase->World.Y == 0))
#else
			if((currac->ai.homebase) && (currac->ai.homebase->World.Y == 0))
#endif
			{
				UByte areatype;
				currac->ai.homebase->World.Y = _Collide.GroundAltitude(currac->ai.homebase->World, &areatype, true);
			}

			EvalOrDefault(currac->formation,FormationTypeIndex,form,FTW_LWVIC);

			if ((v1=I.type.Evaluate(estformpos))==ENABLE_COMPLEX_VAL)
				v1=GR_FriendlyScoutType00;
			int squadnum=v1;

			v2=(squadnum);
			if (v2>SQ_BR_START)
				v2=squadrec->AcType();

			if (estformpos==0)
			{
				if (isSGT)
				{
					if (prevSAGsquadron !=squadrec)
					{
						baseSAGshape=ShapeNum(baseSAGshape+1);
						int v1=I.paintrules[0].Evaluate();
						if (v1==ENABLE_COMPLEX_VAL)
							offsetinformationleaderflights=0;
						else
						{
							offsetinformationleaderflights=v1;

						}
					}
					else
						offsetinformationleaderflights+=4;
					prevSAGsquadron =squadrec;
					currac->shape=baseSAGshape;

					formac=1;
				}
				else
				{
					
					if ((formationleaderflights[v2]&0xff)>12)
					{
						formationleaderflights[v2]=(formationleaderflights[v2]&0xff00)+0x100;
					}
					if (formationleaderflights[v2]>=0x100)
					{  
						squadrec=&Node_Data[SquadNum(squadrec->squadron+(formationleaderflights[v2]>>8))];
						v1=squadnum=squadrec->squadron;
						setpointer((ItemBase**)&currac->ai.homebase,squadrec->homeairfield);
					}
					offsetinformationleaderflights=formationleaderflights[v2]&0x0ff;
					if (v2<PT_ME109)
						formationleaderflights[v2]+=realformac/3;
					else
						formationleaderflights[v2]+=4;
				}
				int grpnum=gotgrpnum;
				gotgrpnum++;
				if (I.wpref)
					GR_lastroutefirstwaypoint=I.wpref;

				if (I.wpnum.Evaluate()!=ENABLE_COMPLEX_VAL)
				{
					WayPointPtr w=Persons2::ConvertPtrUID(UniqueID(GR_lastroutefirstwaypoint));
					int i; for (i=I.wpnum.Evaluate();i;i--)
					{
						w=w->next;
					}
					currac->waypoint=w;
					I.wpref=w->uniqueID.count;

				}

				if (I.leader.Evaluate()!=ENABLE_COMPLEX_VAL)
				{	
					if (I.leader.Evaluate()==0)
					{
						if (!isSGT)
							firstac=*ConvertPtrUID(prevflightleader);
						else
							firstac=NULL;
					}
					else
					{
						firstac=*ConvertPtrUID((UniqueID)I.leader.Evaluate());
						if (firstac==NULL)
							_Error.EmitSysErr("Leader not loaded before used");
				 		prevflightleader=currac->uniqueID.count;
					}

					if (!I.wpref)
					{
						I.wpref=firstac->waypoint->uniqueID.count;
					}
				}
				else
				{
				 	prevflightleader=currac->uniqueID.count;
				}
				int wavenum=I.applywave.Evaluate();
				FixUpWaypointsToGroup(grpnum,wavenum,UniqueID(GR_lastroutefirstwaypoint),currac->uniqueID.count,formac,currac);
			}


			if (I.wpref)
				setpointer((ItemBasePtr*)&currac->waypoint,I.wpref);
			else if (estformpos==0)
			{
				assert	(takeoffstate==TOS_SECRET);
				currac->waypoint=NULL;
			}
			else
				currac->waypoint=firstac->waypoint;

			currac->information = IF_OUT_POS;
			currac->vel_x =0;					
			currac->vel_y =0;					
			currac->vel_z =0;					
			currac->fly.cpitch = ANGLES_0Deg;		
			currac->fly.aileron = 0;						
			currac->fly.elevator = 0;					
			currac->fly.rudder = 0;						
			currac->fly.numinsag = 0;
			 
			currac->weap.ShootDelay=0;


			currac->fly.leadflight=firstac;
			if (flleadac==NULL)
			{
				currac->formpos=FormationIndexMIN;
				currac->fly.originalformpos=currac->formpos+(InForm)offsetinformationleaderflights;
				firstac=
					flleadac=
						fllastac=currac;

			}
			else
			{
				if (fllastac==NULL)
				{
					flleadac->fly.nextflight=currac;
					currac->leader=NULL;
					if (wingac==2 && (flleadac->formpos&InWingMAX)==0)
					{
						currac->formpos=flleadac->formpos+(InWing)2;
						currac->fly.originalformpos=flleadac->fly.originalformpos+(InWing)2;
					}
					else
					{
						currac->formpos=flleadac->formpos+(InForm)1;
						currac->fly.originalformpos=flleadac->fly.originalformpos+(InForm)1;
					}
					flleadac=
						fllastac=currac;
				}
				else
				{
					currac->leader=flleadac;
					fllastac->follower=currac;

					currac->formpos=fllastac->formpos+(InWing)1;
					currac->fly.originalformpos=fllastac->fly.originalformpos+(InWing)1;
					fllastac=currac;
				}
			}

			currac->follower=
				currac->fly.nextflight=NULL;

			currac->fly.callname=squadrec->squadron;
			currac->fly.callnum=(currac->formpos&InWingMAX)+(currac->fly.originalformpos&InFormMAX)*5;

			if (_DPlay.Implemented)
			{
				for (ULong n=0;n<MAXPLAYERS;n++)
				{
					if (_DPlay.GameType<DPlay::COMMSQUICKMISSION)
					{
						if (!_DPlay.AllocPacket[n])
						{
							_DPlay.AllocPacket[n]=currac->uniqueID.count;
							currac->uniqueID.commsmove=TRUE;
							break;
						}
					}
				}
			}
				
			{
				currac->ai.pilotnum=ai_info::PROPER_PILOT_MAX+v1;

			}

			currac->classtype=Plane_Type_Translate[v2][0];
#if defined(BOB_LINUX)
			if (getenv("BOB_TRACE_PLAYERSQ"))
				fprintf(stderr,"[psq] group v1=%d PackPlayerSquad=%d isSGT=%d realformac=%d PackPlayerPos=%d match=%d piloted=%p\n",
					v1,(int)Pack_PlayerSquad,(int)isSGT,(int)realformac,(int)Pack_PlayerPos,(int)(v1==Pack_PlayerSquad),(void*)pilotedaircraft);
#endif
#if defined(BOB_LINUX)
			bob_mpx_match(v1, isSGT, realformac, currac);
#endif
			if (v1==Pack_PlayerSquad)
			{
				if (isSGT)
				{
					if (realformac<=Pack_PlayerPos)
						Pack_PlayerPos-=realformac;
					else
						if (pilotedaircraft==NULL)
							pilotedaircraft=currac;


				}
				else
				{
					Pack_PlayerPos--;
					if ((int)Pack_PlayerPos==-1)
						pilotedaircraft=currac;
				}
#if defined(BOB_LINUX)
				if (getenv("BOB_TRACE_PLAYERSQ") && pilotedaircraft==currac)
					fprintf(stderr,"[psq] PILOTED assigned: v1(squad)=%d v2(actype)=%d classtype->planetext=%d visible=%d\n",
						v1,(int)v2,(int)currac->classtype->planetext,(int)currac->classtype->visible);
#endif
			}
			currac->fly.expandedsag=NULL;

			for(SWord i = 0; i < 4; i++)
			{
					currac->fly.fuel_content[i] = currac->classtype->fueltankcap[i] * 1000;
			}

			currac->sentexpanded=FALSE;
			currac->sentcontracted=FALSE;
	

			if (isSGT)
			{
				instancesSAG[v2]+=realformac;
			}
			else
			{
				instancesAC[v2]++;
			}	

			HP	hp;
			if (!I.attitude.EvalA(hp))
			{
				currac->hdg=hp.H;
				currac->pitch=hp.P;
				if (currac->pitch+ANGLES_30Deg >>ANGLES_60Deg)
					currac->pitch=ANGLES_0Deg;
			}
			else
				currac->pitch=ANGLES_180Deg;

			if ((v1=I.shape.Evaluate(estformpos))==ENABLE_COMPLEX_VAL)
				if (!isSGT)
					currac->shape=currac->GetDrawShape();
				else
				{}	
			else
				currac->shape=(ShapeNum)v1;

			currac->roll=ANGLES_0Deg;
  			currac->fly.rpm = currac->classtype->maxrpm;
			currac->fly.thrustpercent = 0;


			currac->ai.manoeuvre=MANOEUVRE_SELECT;
			currac->manoeuvretime=0;
			currac->ai.ManStep=PHASE0;
			currac->slowdownleader=FALSE;
			currac->ai.LastAction()=wpacnoactionno;
			currac->information=IF_OUT_POS;

			currac->CommsOwner=UID_NULL;

			if ((v1=I.movecode.Evaluate(estformpos))==ENABLE_COMPLEX_VAL)
				currac->movecode=AUTO_FOLLOWWP;
			else
				if (v1>AUTO_COMBAT)
				{
					currac->movecode=AUTO_COMBAT;
					currac->ai.manoeuvre=MANOEUVRE(v1-AUTO_COMBAT);
				}
				else
					currac->movecode=AutoMoveCodeTypeSelect(v1);

			ULong drec,usedval;
			FormOrDefault(drec,int,squadname,-1);
			if (drec == 0xFFFFFFFF)
			{
				usedval = currac->classtype->planetext;
				if (usedval >= PT_GER_FLYABLE)
				{
					usedval -= PT_GER_FLYABLE;
					usedval |= GRUPPENMASK;
				}
				else
					usedval -= PT_BRIT_FLYABLE;
			}
			else
				usedval = drec;
			
			currac->ai.diaryptr = Squad_Diary.GetDiaryPtr(usedval);
			if (drec == 0xFFFFFFFF)
				currac->ai.diaryptr->noaclaunched++;

			FormOrDefault(currac->ai.morale,MoraleType,morale,squadrec->averagemorale);
			FormOrDefault(currac->ai.radiosilent,Bool,radiosilence,FALSE);
			
			if ((getenv("BOB_HIST_TACTICS") && getenv("BOB_HIST_TACTICS")[0] == '0') ? (currac->nationality == NAT_RED) : (currac->nationality == NAT_BLUE))
			{
				currac->ai.elementtactics = LOOSEDEUCE;
			}else
			{
				currac->ai.elementtactics = WELDEDWING;
			}
			currac->ai.squadrontactics = LOOSEDEUCE;
			currac->ai.flighttactics = LOOSEDEUCE;
			currac->ai.firsttactic     = TACTIC_NULL;
			for(int n = 0; n < 4; n++)
				currac->ai.spottedunfriendly[n] = NULL;

			int combskill,flyskill;
			FormOrDefault(combskill,int,skill,squadrec->averageskill);

			currac->ai.combatskill=SkillType(	((GR_GlobalSkillMax-GR_GlobalSkillMin)*combskill)/SKILL_MAX
												+GR_GlobalSkillMin
											);

			FormOrDefault((UWord&)cols[COLS_BOMBS],int,bombs,0);


			if ((v1=I.target.Evaluate(estformpos))==ENABLE_COMPLEX_VAL || v1==0)
				currac->ai.unfriendly=NULL;
			else
				if (v1!=0)
					setpointer((ItemBase**)&currac->ai.unfriendly,UniqueID(v1));
				else
					currac->ai.unfriendly=NULL;

			if ((v1=I.attacker.Evaluate(estformpos))==ENABLE_COMPLEX_VAL || estformpos==0)
				currac->ai.attacker=NULL;
			else
				if (v1!=0)
					setpointer((ItemBase**)&currac->ai.attacker,UniqueID(v1));
				else
					currac->ai.attacker=NULL;

			if (firstobject==IllegalSepID)
				firstobject=currac->uniqueID.count;

			int dutyval;
			EvalOrDefault(dutyval,int,duty,PACK_AM_ESCORT);
			currac->duty=dutyval&PACK_AM_MAINMETHOD_MASK;
			currac->ai.submethod=ai_info::SubMethod(dutyval>>PACK_AM_SUBMETHOD_SHIFT);
			if (I.applywave.Evaluate()==-3)
				currac->ai.submethod=ai_info::SubMethod(currac->ai.submethod|ai_info::SM_RETURN_ESCORT);

			int	pattern;
			EvalOrDefault(pattern,int,pattern,0);

			FormOrDefault(currac->vel_,int,vel,currac->classtype->cruisevel);
			if (estformpos==0)
			{
				EventVal* pos=&I.position;

				if (takeoffstate==TOS_TAKINGOFF)
				{
#ifdef REPLAYWPCHECK
					FILE* fp;
					if (_Replay.Record)
						fp=fopen("wptrgchr.txt","at");
					else
						fp=fopen("wptrgchp.txt","at");

					UWord uid=currac->uniqueID.count;
					UWord wid;
					UWord trg;
					
					if (currac->waypoint)
					{
						wid=currac->waypoint->uniqueID.count;

						if (currac->waypoint->target)
							trg=currac->waypoint->target->uniqueID.count;
						else
							trg=0;
					}
					else
					{
						wid=0;
						trg=0;
					}

					fprintf(fp,"AC:%x WP:%x WPT:%x\n",uid,wid,trg);
					fclose(fp);

					if (uid==0xf11)
					{
						int bp=0;
					}
#endif

					currac->World=currac->waypoint->target->World;
					currac->fly.pModel->GroundHeight = currac->ai.homebase->World.Y;
					if (currac->World.Y==0)
						currac->World.Y=currac->ai.homebase->World.Y;

					currac->World.Y = currac->fly.pModel->GroundHeight + currac->classtype->deckshunt;
					AddToWorld(currac);
					UniqueID hb=currac->ai.homebase->uniqueID.count;
					if (	currac->waypoint->target->SGT!=hb
						&&	currac->waypoint->target!=currac->ai.homebase)
					{
						INT3;
						if (currac->waypoint->target->SGT)
							hb=currac->waypoint->target->SGT;
						else
							hb=currac->waypoint->target->uniqueID.count;
					}
					int i; for (i=RunwayEBAND;i<BlokeBAND;i++)
					{
						ItemPtr p=ConvertPtrUID(UniqueID(i));
						if (p && p->SGT==hb)
						{
							currac->InterceptandRange(&p->World);
							currac->hdg	= currac->HdgIntercept;
							currac->pitch= ANGLES_0Deg;
						}
					}
					if (I.movecode.Evaluate()!=AUTOSAG_WAITTAKEOFF)
					{
						I.wpref=UID_NULL;	
						WayPointPtr w=currac->waypoint;
						if (w->skipunder==UID_NULL)
							w=w->next;
						else
						{
							while (w->wpname!=WPNAME_BombRendezvous && w->wpname!=WPNAME_EscRendezvous)
								w=w->next;
							if (I.applywave.Evaluate()==-3)
								while (w->wpname!=WPNAME_EscDisperse)
									w=w->next;
							else
								if ((currac->formation&FORMTYPE_COURSESEL)>FTC_RAF)
									while (w->wpname!=WPNAME_EscRendezvous)
										w=w->next;
						}
						currac->waypoint=w;
					}

					currac->vel_ = currac->vel_x = currac->vel_y = currac->vel_z = 0;
					currac->pitch = currac->classtype->deckangle;
					currac->fly.thrustpercent = 0;
					currac->fly.pModel->GroundHeight = currac->ai.homebase->World.Y;
					currac->World.Y = currac->fly.pModel->GroundHeight + currac->classtype->deckshunt;
					currac->roll = ANGLES_0Deg;

				}
				else
				{
					if (pos->complex)
						setposition(currac,*pos,TRUE);
					else
						setfollowerposition(currac);
				}
				make_events(I.events,currac);
			}
			else
			{
				if(		(firstac->movecode==AUTO_WAIT4TIME) 
					||	(firstac->movecode==AUTO_TAKEOFF) 
					||	(firstac->movecode==AUTO_TRAININGTAKEOFF)	)
				{
					currac->vel_ = currac->vel_x = currac->vel_y = currac->vel_z = 0;
					currac->pitch = firstac->pitch;
					currac->hdg = firstac->hdg;
					currac->roll = ANGLES_0Deg;
					currac->fly.pModel->GroundHeight = firstac->fly.pModel->GroundHeight;
					currac->World.Y = firstac->World.Y;
					currac->fly.thrustpercent = 0;
				}
			}

 			if (currac->pitch == ANGLES_180Deg)
 				SetAngles (currac);

			if (isSGT)
			{
				Float fuelchange=1.0;
				if (damagetable[QMD_FUELKILOS]!=0xffff)
				{
					int loadedfuel=currac->fly.fuel_content[0]+currac->fly.fuel_content[1]+currac->fly.fuel_content[2]+currac->fly.fuel_content[3];
					fuelchange=damagetable[QMD_FUELKILOS]*100000.0/loadedfuel;
				}
				if (damagetable[QMD_FUELPERCENT]!=0xffff)
					fuelchange=damagetable[QMD_FUELPERCENT]/100.0;
				if (fuelchange!=1.0)
				{
					currac->fly.fuel_content[0]*=fuelchange;
					currac->fly.fuel_content[1]*=fuelchange;
					currac->fly.fuel_content[2]*=fuelchange;
					currac->fly.fuel_content[3]*=fuelchange;
				}
				currac->PatchGroupAndAnim(currac->classtype->SAGsubshape,realformac);
				if((takeoffstate == TOS_TAKINGOFF) || (currac->movecode == AUTOSAG_LAST))
				{
					if (currac->duty>=PACK_AM_ESCORT)
						currac->PatchGroupAndAnim(&TakeOff_FormationWing.formationtype,&TakeOff_FormationSquad.formationtype,4);
					else
						currac->PatchGroupAndAnim(&TakeOff_FormationWing.formationtype,&TakeOff_FormationSquad.formationtype);
					currac->vel_ = currac->vel_x = currac->vel_y = currac->vel_z = 0;
				}
			}
#if defined(BOB_LINUX)
			if (estformpos==0 && getenv("BOB_TRACE_QMSPAWN"))
			{
				bool bad = (currac->World.X==0 && currac->World.Z==0) || bob_qmspawn_lastrv==IllegalSepID;
				fprintf(stderr,"[qmspawn] side=%d pt=%d type=%d count=%d takeoff=%d pos=(%ld,%ld,%ld) posid=0x%x\n",
					(int)currac->nationality,(int)currac->classtype->planetext,(int)I.type.Evaluate(),(int)realformac,(int)(takeoffstate==TOS_TAKINGOFF),
					(long)currac->World.X,(long)currac->World.Y,(long)currac->World.Z,(unsigned)bob_qmspawn_lastrv);
				if (bad) fprintf(stderr,"[qmspawn] WARNING: group type=%d at origin or illegal position id (0x%x)\n",
					(int)I.type.Evaluate(),(unsigned)bob_qmspawn_lastrv);
				if (bad) { int _gr=I.position.UsesGlobRef(); fprintf(stderr,"[qmspawn]   position uses global index %d (value 0x%x) squadname-eval=%d firstobject=%d\n",_gr,(_gr>=0&&_gr<400)?(unsigned)Persons2::GetLoc(_gr):0u,(int)I.type.Evaluate(),(int)firstobject); }
			}
#endif
			if(estformpos)
			{
				setfollowerposition(currac);
				if(currac->vel_ == 0)
				{
					currac->World.Y = firstac->World.Y;
					currac->fly.pModel->GroundHeight = firstac->fly.pModel->GroundHeight;
				}
			}
			else
			{

			}

			int	pilotmarking=squadrec->markingscheme
						+0x10000*( (currac->fly.originalformpos&InWingMAX)+ (currac->fly.originalformpos&InFormMAX)*wingac);
			if (squadrec->markingscheme<64000)
					pilotmarking=squadrec->markingscheme
							+0x10000*((currac->formpos&InWingMAX)+ (currac->formpos&InFormMAX)*wingac)
							+1600*(	offsetinformationleaderflights/4 );
			if (!isSGT)
			{
				ColourRulePlayerSquadron(currac,currac->formpos,cols,pilotmarking,damagetable);
				if (takeoffstate==TOS_TAKINGOFF)
					currac->fly.pModel->GearDown(currac);
				else
					currac->fly.pModel->GearUp(currac);

				SHAPE.BombBayDoors(currac, ANIM_BOMBDOORS_CLOSE, true);
			}
			else
				currac->ai.Lettering()=pilotmarking;
			logUID(currac);
			if (I.uid.Evaluate() !=ENABLE_COMPLEX_VAL && I.uid.Evaluate()<0)
			{
					SetLoc(-I.uid.Evaluate(),currac->uniqueID.count);
					useUID(currac,UniqueID(I.uid.Evaluate()));
			}
			
			currac->AddToList();

			--formac;
			if (--inwingcount==0)
			{
		 		inwingcount=wingac;
		 		fllastac=NULL;
				if (wingac==2 && (formac&2))
					estformpos+=(InWing)1;
				else
				{
			 		estformpos+=(InForm)1;
				}
			}
			else
				estformpos+=(InWing)1;

		} while (formac);

		if (I.follower.Evaluate()!=ENABLE_COMPLEX_VAL)
		{
			AirStrucPtr f=*ConvertPtrUID((UniqueID)I.follower.Evaluate());
			if (f==NULL)
				_Error.EmitSysErr("Follower not yet defined!");
			f->fly.leadflight=firstac;
		}
		fixupengagements(firstac);
	}
}

void	Persons3::fixupengagements(AirStrucPtr	firstac)
{
	AirStrucPtr attacker=firstac->ai.attacker;
	if (	firstac->ai.unfriendly
		&&	(int)(intptr_t)firstac->ai.unfriendly !=-1
		&& 	firstac->ai.unfriendly->Status.size==AIRSTRUCSIZE	)
	{
		AirStrucPtr	eye=firstac;
		AirStrucPtr trg=*firstac->ai.unfriendly;
		fixupengagements(eye,trg);
		if (	trg->ai.unfriendly==eye
			&&	attacker!=trg	)
		{
			AirStrucPtr	eye=trg;
			AirStrucPtr trg=firstac;
			fixupengagements(eye,trg);
		}
	}
	if (	attacker
		&&	(int)(intptr_t)attacker!=-1	)
	{
			AirStrucPtr	eye=attacker;
			AirStrucPtr trg=firstac;
			fixupengagements(eye,trg);
	}
}

void	Persons3::fixupengagements(AirStrucPtr	eyeF,AirStrucPtr trg)
{
	trg->ai.attacker=eyeF;
	AirStrucPtr	trgF=trg;
	forever
	{
		AirStrucPtr eye=*eyeF->follower;
		while (eye)
		{
			AirStrucPtr trgE=Art_Int.SetFollowerWhoCanEngage(eye,trgF);
			if (trg)
				trgF=trgE;
			eye->ai.unfriendly=trgE;

			if (trgE && trgE->uniqueID.commsmove)
				eye->CommsOwner<<=trgE->uniqueID.count;

			if (trgE && trgE->ai.attacker!=NULL)
				trgE->ai.attacker=eye;
			eye=*eye->follower;
		}

		eyeF=eyeF->fly.nextflight;
		breakif (eyeF==NULL);
		AirStrucPtr trgF=Art_Int.SetFlightWhoCanEngage(eyeF,trg);
		if (trgF)
			trg=trgF;
		eyeF->ai.unfriendly=trgF;

		if (trgF && trgF->uniqueID.commsmove)
			eyeF->CommsOwner<<=trgF->uniqueID.count;

		if (trgF && trgF->ai.attacker!=NULL)
			trgF->ai.attacker=eyeF;
	};
}

enum	{WP_SKIP_BASE=UID_BIT14,WP_SKIP_GROUP=64,WP_SKIP_WAVE_BASE=UID_BIT15};
UniqueID	Persons3::make_waypoint(info_waypoint& I)
{
	if(gotgrpnum)
	{
		FixWavesToLastRoute();

		gotgrpnum=0;
		gotgrpflags=0xffff0000;
		nextwpname=WPNAME_None;
		nextwpnum=1;
		GR_lastroutefirstwaypoint=UID_NULL;
	}

	if (justscanning)
	{

		if (I.uid.Evaluate()>=0)
			 UsedFixedUID=TRUE;
		return (UID_Null);
	}
	int v1;
	if ((v1=I.useexistingWP.Evaluate())!=ENABLE_COMPLEX_VAL)
	{
		if (I.prevwp!=IllegalSepID)
		{
			WayPointPtr p,n;
			p=*ConvertPtrUID(I.prevwp);
			n=*ConvertPtrUID(UniqueID(v1));
			if (p==NULL || n==NULL)
				_Error.EmitSysErr("Can't link together unloaded waypoints");
			p->next=n;
			n->prev=p;
		}
		return UniqueID(v1);
	}
	else
	{
		WayPointPtr	newwaypoint=new WayPoint;
		if (I.events!=NULL)
		{
			newwaypoint->Status.deaded=TRUE;
			make_events(I.events,newwaypoint);
		}
 		newwaypoint->Status.deaded=FALSE;
		newwaypoint->ETA = 0;
		if ((v1=I.etas.Evaluate())!=ENABLE_COMPLEX_VAL)
			newwaypoint->ETA += v1*100;
		if ((v1=I.etam.Evaluate())!=ENABLE_COMPLEX_VAL)
			newwaypoint->ETA += v1*60*100;
		if ((v1=I.etah.Evaluate())!=ENABLE_COMPLEX_VAL)
			newwaypoint->ETA += v1*60*60*100;
		if ((v1=I.uid.Evaluate())<0)
		{
			newwaypoint->uniqueID.count=assignuid(WayPointBAND);
			if (-v1>=SGR_WPP_TakeOff && -v1<=SGR_WPP_Landing)
			{
				nextwpname=WPNames(-v1-SGR_WPP_TakeOff+WPNAME_TakeOff);
				nextwpnum=0;
			}
			else
			if (-v1>=SGR_WPP_Msg0 && -v1<=SGR_WPP_Msg9)
			{
				nextwpname=WPNames(-v1-SGR_WPP_Msg0+WPNAME_Msg0);
				nextwpnum=0;
			}
			else
			switch (-v1)
			{
				case	SGR_WPC_TakeOff:	nextwpname=WPNAME_TakeOff;	break;	
				case	SGR_WPC_Target:		nextwpname=WPNAME_Target;	break;
				case	SGR_WPC_PatrolS:	nextwpname=WPNAME_PatrolS;	break;
				case	SGR_WPC_PatrolE:	nextwpname=WPNAME_PatrolE;	break;
				case	SGR_WPC_Landing:	nextwpname=WPNAME_Landing;	break;
				case	SGR_WPC_FighterLimit:nextwpname=WPNAME_109Break;break;
			}
		}
		else
		{
			newwaypoint->uniqueID.count=UniqueID(v1);
		}
		if (GR_lastroutefirstwaypoint==UID_NULL)
			GR_lastroutefirstwaypoint=newwaypoint->uniqueID.count;

		newwaypoint->wpname=nextwpname;
		newwaypoint->wpnum=nextwpnum++;
		EvalOrDefault(newwaypoint->_vel,int,vel,0);

		if (I.position.complex)
			setposition(newwaypoint,I.position,FALSE);
		else
			newwaypoint->World.X=
				newwaypoint->World.Y=
					newwaypoint->World.Z=
						0;

		WayPointPtr	tmpwp=NULL;
		if (I.prevwp!=IllegalSepID)
		{
			tmpwp=ConvertPtrUID(I.prevwp);
			assert((tmpwp)&&("nested route must exist"));
		}

		if ((v1=I.target.Evaluate())==ENABLE_COMPLEX_VAL)
			newwaypoint->target=NULL;
		else
		{
#if defined(BOB_LINUX)
			if (getenv("BOB_TRACE_PLAYERSQ") && v1>=SagBAND && v1<SagBANDEND && !ConvertPtrUID(UniqueID(v1)))
				fprintf(stderr,"[psq] WP target uid=%x unloaded: wp uid=%x wpname=%d wpnum=%d pos=%d applygroup=%d prevwp=%x sgt=%x\n",(unsigned)v1,(unsigned)newwaypoint->uniqueID.count,(int)newwaypoint->wpname,(int)newwaypoint->wpnum,(int)(I.position.complex?1:0),(int)I.applygroup.Evaluate(),(unsigned)I.prevwp,(unsigned)I.SGT);
#endif
			if (v1<0x4000)
				setpointer((ItemBase**)&newwaypoint->target,UniqueID(v1));
			else
				newwaypoint->target=(Item*)tmpwp;
			
			if ((int)(intptr_t)newwaypoint->target==-1)
				NOP;
			if((int)(intptr_t)newwaypoint->target!=-1 && newwaypoint->target->World.Y == 0)
			{
				UByte areatype;
				newwaypoint->target->World.Y = _Collide.GroundAltitude(newwaypoint->target->World, &areatype, true);
			}
		}

#ifdef REPLAYWPCHECK
		FILE* fp;

		if (_Replay.Record)
			fp=fopen("wptrgr.txt","at");
		else
			fp=fopen("wptrgp.txt","at");

		UWord trg,uid;
		uid=newwaypoint->uniqueID.count;
		if (newwaypoint->target)
			trg=newwaypoint->target->uniqueID.count;
		else
			trg=0;
		fprintf(fp,"WP: %x trg: %x\n",uid,trg);
		fclose(fp);

		if (uid==322)
		{
			int bp=0;
		}
#endif
		if ((v1=I.range.Evaluate())!=ENABLE_COMPLEX_VAL)
			if (I.rangeispercent)
			{
				assert(tmpwp&&"RangePC but no prev");
				SLong r;
				ANGLES b,a;
				Math_Lib.HighIntercept(	tmpwp->World.X-newwaypoint->World.X,
									tmpwp->World.Y-newwaypoint->World.Y,
									tmpwp->World.Z-newwaypoint->World.Z,
									r,b,a);
				if (r>1000000)
					r=(r/100)*v1;
				else
					r=(r*v1)/100;
				newwaypoint->range=r;
			}
			else
				newwaypoint->range=v1;
		else
			newwaypoint->range=0;

		if (I.applygroup.Evaluate()!=ENABLE_COMPLEX_VAL)
		{
			gotgrpflags|=1<<I.applygroup.Evaluate();
			newwaypoint->skipunder=UniqueID((WP_SKIP_BASE)+(I.applygroup.Evaluate()*WP_SKIP_GROUP));
			newwaypoint->skipover=UniqueID(newwaypoint->skipunder+63);
			if (I.applyflight.Evaluate()!=ENABLE_COMPLEX_VAL)
			{
				newwaypoint->skipunder=UniqueID(newwaypoint->skipunder+I.applyflight.Evaluate()*4);
				newwaypoint->skipover=UniqueID(newwaypoint->skipunder+3);
			}
			if (I.applyelt.Evaluate()!=ENABLE_COMPLEX_VAL)
			{
				newwaypoint->skipunder=UniqueID(newwaypoint->skipunder+I.applyelt.Evaluate()*2);
				newwaypoint->skipover=UniqueID(newwaypoint->skipunder+1);
			}
		}
		int aw=I.applywave.Evaluate();
		if (aw!=ENABLE_COMPLEX_VAL)
		{
			if (aw<0)
			{
				newwaypoint->skipunder=UniqueID(WP_SKIP_WAVE_BASE-aw);
				newwaypoint->skipover=UniqueID(WP_SKIP_WAVE_BASE);
			}
			else
			{
				newwaypoint->skipunder=UniqueID(WP_SKIP_WAVE_BASE+aw);
				newwaypoint->skipover=UniqueID(WP_SKIP_WAVE_BASE+1);
			}
		}


		EvalOrDefault(newwaypoint->action,BFieldWaypointActions,wpact,wpacnoactionno);
		logUID(newwaypoint);
#if defined(BOB_LINUX)
		if (getenv("BOB_TRACE_VEC"))
			fprintf(stderr,"[vecwp] wp=%x script-uid=%d posglob=%d tgtglob=%d World=(%ld,%ld,%ld) tgt=%x range=%ld eta=%ld act=%d\n",(unsigned)newwaypoint->uniqueID.count,(int)I.uid.Evaluate(),
				(int)I.position.UsesGlobRef(),(int)I.target.UsesGlobRef(),(long)newwaypoint->World.X,(long)newwaypoint->World.Y,(long)newwaypoint->World.Z,
				newwaypoint->target&&(intptr_t)newwaypoint->target!=-1?(unsigned)newwaypoint->target->uniqueID.count:0u,(long)newwaypoint->range,(long)newwaypoint->ETA,(int)newwaypoint->action);
#endif
		if (I.uid.Evaluate() !=ENABLE_COMPLEX_VAL && I.uid.Evaluate()<0)
		{
				SetLoc(-I.uid.Evaluate(),newwaypoint->uniqueID.count);
				useUID(newwaypoint,UniqueID(I.uid.Evaluate()));
		}
		if (tmpwp)
		{
			tmpwp->next=newwaypoint;
			newwaypoint->prev=tmpwp;
		}
		else
			newwaypoint->prev=NULL;
		newwaypoint->next=NULL;
		return(newwaypoint->uniqueID.count);
	}
}

void	Persons3::FixWavesToLastRoute()
{
	if (GR_lastroutefirstwaypoint)
	{
		for (WayPoint* wp=ConvertPtrUID(UniqueID(GR_lastroutefirstwaypoint));wp;wp=wp->next)
		{
			if (wp->World.Y==0x80000000 || wp->World.Y==0x40000000)
				NOP;
			if (wp->skipover==WP_SKIP_WAVE_BASE)
			{
				if (lastroutenegwaveacs[wp->skipunder-WP_SKIP_WAVE_BASE][1])
				{
					wp->skipover=	lastroutenegwaveacs[wp->skipunder-WP_SKIP_WAVE_BASE][1];
					wp->skipunder=	lastroutenegwaveacs[wp->skipunder-WP_SKIP_WAVE_BASE][0];
				}
				else
				{
					wp->skipover=IllegalSepID;
					wp->skipunder=IllegalSepID;
				}
			}
			elseif (wp->skipover==WP_SKIP_WAVE_BASE+1)
			{
				if (lastrouteposwaveacs[wp->skipunder-WP_SKIP_WAVE_BASE][1])
				{
					wp->skipover=	lastrouteposwaveacs[wp->skipunder-WP_SKIP_WAVE_BASE][1];
					wp->skipunder=	lastrouteposwaveacs[wp->skipunder-WP_SKIP_WAVE_BASE][0];
				}
				else
				{
					wp->skipover=IllegalSepID;
					wp->skipunder=IllegalSepID;
				}
			}
		}
	}
	GR_lastroutefirstwaypoint=NULL;
	{int i; for (i=0;i<10;i++)
		lastrouteposwaveacs[i][0]=lastrouteposwaveacs[i][1]=UID_NULL;
	}
	{int i; for (i=0;i<4;i++)
		lastroutenegwaveacs[i][0]=lastroutenegwaveacs[i][1]=UID_NULL;
	}
}
void	Persons3::FixUpWaypointsToGroup(int grpnum,int wavenum,UniqueID route,UniqueID leader,int numinflight, AirStrucPtr leaderptr)
{
	if (wavenum!=ENABLE_COMPLEX_VAL)
	{
		PairUID* table=lastrouteposwaveacs;
		if (wavenum<0)
		{
			table=lastroutenegwaveacs;
			wavenum=-wavenum;
		}
		if (table[wavenum][0]==0)
		{
			table[wavenum][0]=UniqueID(leader-(numinflight-1));
			table[wavenum][1]=leader;
		}
		else
		if (leader<table[wavenum][0])
		{
			assert(leader+1==table[wavenum][0]);
			table[wavenum][0]=UniqueID(leader-(numinflight-1));
		}
		else
		{
			table[wavenum][1]=leader;
		}
	}

	grpnum=(WP_SKIP_BASE)+(grpnum*WP_SKIP_GROUP);
	int grpnumupper=grpnum+numinflight-1;
	int grpnummax=grpnum+WP_SKIP_GROUP-1;
	ItemPtr airfieldalias=NULL;
	for(WayPointPtr w=*ConvertPtrUID(route);w;w=w->next)
	{
		bool	forthisac=false;
		if (w->skipunder==UID_NULL)
			forthisac=true;
		else
		if (	w->skipunder>=grpnum
			&&	w->skipunder<=grpnummax)
			if (w->skipunder<=grpnumupper)
			{
				forthisac=true;
				w->skipunder=UniqueID(w->skipunder-grpnum+leader);
				if (w->skipover<=grpnumupper)
					w->skipover=UniqueID(w->skipover-grpnum+leader);
				else
					w->skipover=UniqueID(leader+numinflight-1);
			}
		if (forthisac)
			if (w->action==wpatakeoffno || w->action==wpalandingno)
			{
				if (airfieldalias==NULL)
				{
					airfieldalias=w->target;
					if (!airfieldalias)
					{
						AirStrucPtr a=leaderptr;
						if (a)
							airfieldalias=a->ai.homebase;
					}
					else
					{
						if (airfieldalias->SGT)
							airfieldalias = NULL;
					}

					if (airfieldalias)
					{
						UniqueID SGT=airfieldalias->uniqueID.count;
						ItemPtr q=airfieldalias;
						int i; for (i=RunwaySBAND;i<RunwayEBAND;i++)
						{
							ItemPtr p=Persons2::ConvertPtrUID(UniqueID(i));
							if (p && p->SGT==SGT)
								if (!p->Status.deaded)
								{
									p->Status.deaded=TRUE;
									airfieldalias=p;
									break;
								}
								else
									q=p;
						}
						if (i==RunwayEBAND)
							airfieldalias=q;
					}
				}

				if (airfieldalias)
				{
					w->target=airfieldalias;
					w->World.X=0;
					w->World.Z=0;
				}
			}

	}
}

int	Persons3::make_itemgroupcount(EventVal& E)
{
	return E.Evaluate();
}

void	Persons3::make_itemS(info_itemS& I,bool enabled)
{
	if (!enabled)
		return;
	if (justscanning)
	{
		if (I.uid.Evaluate()>=0)
			 UsedFixedUID=TRUE;
		return;
	}

	if (_DPlay.PlayerCreated && _DPlay.GameType<DPlay::COMMSQUICKMISSION)
	{

		if (I.band.Evaluate()==BarrageBalloonBAND || I.shape.Evaluate()==BALGRP)
			return;
	}

	itemptr	tmpitem = new item;
	tmpitem->SGT=I.SGT;
	make_events(I.events,tmpitem);
	if (I.uid.Evaluate()<0)
		if (I.band.Evaluate()==ENABLE_COMPLEX_VAL)
			tmpitem->uniqueID.count=assignuid(NeutMiscBAND);
		else
			tmpitem->uniqueID.count=assignuid(UniqueIDBand(I.band.Evaluate()));
	else
		tmpitem->uniqueID.count=UniqueID(I.uid.Evaluate());
	int sh=I.shape.Evaluate();
	if (sh==ENABLE_COMPLEX_VAL)
		_Error.EmitSysErr("Shape not set in item");
	*shapefield|=
		(tmpitem->shape=(ShapeNum)I.shape.Evaluate());

	if (tmpitem->shape == BALGRP)
		SHAPE.InitialiseBalloonGroup(tmpitem);

	setposition(tmpitem,I.position,TRUE);
	logUID(tmpitem);
	if (I.uid.Evaluate() !=ENABLE_COMPLEX_VAL && I.uid.Evaluate()<0)
	{
		SetLoc(-I.uid.Evaluate(),tmpitem->uniqueID.count);
		useUID(tmpitem,UniqueID(I.uid.Evaluate()));
	}
	if (firstobject==IllegalSepID)
		firstobject=tmpitem->uniqueID.count;

}

void	Persons3::make_gndgrp(info_grndgrp& I)
{
	if (justscanning)
	{

		if (I.uid.Evaluate()>=0)
			 UsedFixedUID=TRUE;

		return;
	}
	int inform=I.inform.Evaluate();
	if (inform==ENABLE_COMPLEX_VAL)
		inform=1;
	if (inform<=-1)
	{
		inform=GR_FormSize00/-inform;
		if (inform<4)
		{
			inform=8;
			if (inform>GR_FormSize00)
				inform=GR_FormSize00;
			GR_FormSize00-=inform;
			if (GR_FormSize00!=0 && GR_FormSize00<inform)
			{
				GR_FormSize00+=inform;
				inform=GR_FormSize00/2;
				GR_FormSize00-=inform;
			}
		}
	}

	gotgrpnum=-1;
	if (inform)
	{
FormationItemPtr
		leadtruck=NULL,
		prevtruck=NULL,
		currtruck=NULL;
		FormationIndex	estformpos=FormationIndexMIN;
		int v1,v2;
		if ((v1=I.leader.Evaluate())!=ENABLE_COMPLEX_VAL)
		{
			prevtruck=
				leadtruck=*ConvertPtrUID((UniqueID)v1);
			if (leadtruck==NULL)
				_Error.EmitSysErr("Specified Lead truck not yet defined.");
		}
		bool	gotGRoverride=false;
		while (inform--)
		{
			currtruck=new	FormationItem;
			currtruck->SGT=I.SGT;
			if (leadtruck==NULL)
			{
				leadtruck=currtruck;
				currtruck->leader=NULL;
				currtruck->formpos=FormationIndexMIN;
			}
			else
			{
				currtruck->leader=leadtruck;
				prevtruck->follower=currtruck;
				currtruck->formpos=prevtruck->formpos+(InWing)1;
			}
			currtruck->follower=NULL;


			FormOrDefault(currtruck->nationality,Nationality,nat,NAT_RED);
			EvalOrDefault(currtruck->formation,FormationTypeIndex,form,FTW_LWVIC);
			if ((v1=I.uid.Evaluate(estformpos))<0)
				if ((v2=I.band.Evaluate(estformpos))==ENABLE_COMPLEX_VAL)
						currtruck->uniqueID.count=assignuid(BritMobileBAND);
				else
					currtruck->uniqueID.count=assignuid((UniqueIDBand)v2);
			else
				if (ConvertPtrUID(UniqueID(v1)))
				{
					currtruck->uniqueID.count=assignuid(getbandfromUID(UniqueID(v1)));
					if (I.SGT==UID_NULL)
						currtruck->SGT=UniqueID(v1);
				}
				else
				{
					currtruck->uniqueID.count=UniqueID(v1);
					if (v1==GR_ItemInfoOverride)
					{
						gotGRoverride=true;
						if (GR_redstrength>=100)
							inform=1;
						else
							inform=1+( inform*(101-GR_redstrength) )/100;
					}
				}

			if ((v1=I.type.Evaluate(estformpos))==ENABLE_COMPLEX_VAL)
				currtruck->classtype=Plane_Type_Translate[PT_ATruck]_;
			else
				currtruck->classtype=Plane_Type_Translate[(v1)]_;

			if ((v1=I.shape.Evaluate(estformpos))==ENABLE_COMPLEX_VAL)
				currtruck->shape=currtruck->classtype->visible;
			else
				currtruck->shape=(ShapeNum)v1;


			EvalOrDefault(currtruck->movecode,AutoMoveCodeTypeSelect,movecode,AutoMoveCodeTypeSelect(GR_TruckMoveCode));
			currtruck->manoeuvretime=0;
			currtruck->slowdownleader=FALSE;
			currtruck->information=IF_OUT_POS;
			currtruck->vel_x =0;
			currtruck->vel_y =0;
			currtruck->vel_z =0;

			FormOrDefault(currtruck->vel_,int,vel,VEL_10KT);
			
			setpointer((ItemBasePtr*)&currtruck->waypoint,I.wpref);
			currtruck->roll=ANGLES_0Deg;
			currtruck->pitch=ANGLES_180Deg;
			if (gotGRoverride)
			{
				for (int wpcount=GR_ItemWpOverride;wpcount;wpcount--)
					if (currtruck->waypoint->next)
						currtruck->waypoint=currtruck->waypoint->next;
					else
					{
						currtruck->movecode=AUTO_NOPPILOT;
						currtruck->pitch=ANGLES_0Deg;
						currtruck->HdgIntercept=ANGLES_90Deg;
						if (currtruck->waypoint->prev)
							currtruck->InterceptandRange(&currtruck->waypoint->prev->World,&currtruck->waypoint->World);
						currtruck->hdg=currtruck->HdgIntercept;

					}
			}


			if (currtruck->formpos==0)
				if (gotGRoverride)
				{
					if (I.position.EvalW(currtruck->World))
					{
						currtruck->World.Y=0;
					}
					currtruck->World.X=GR_ItemXOverride;
					currtruck->World.Z=GR_ItemZOverride;
					AddToWorld(currtruck);
				}
				else
					setposition(currtruck,I.position,TRUE);			
			else
				setfollowerposition(currtruck);
			HP	hp;
			if (!I.attitude.EvalA(hp))
			{
				currtruck->hdg=hp.H;
				currtruck->pitch=hp.P;
			}
			else
			{
				if ( currtruck->pitch == ANGLES_180Deg )
					SetAngles (currtruck);						
			}
			logUID(currtruck);
			if (I.uid.Evaluate() !=ENABLE_COMPLEX_VAL && I.uid.Evaluate()<0)
			{
					SetLoc(I.uid.Evaluate(),currtruck->uniqueID.count);
					useUID(currtruck,UniqueID(I.uid.Evaluate()));
			}
			currtruck->AddToList();
				
			estformpos+=(InForm)1;
			prevtruck=currtruck;
		}
		make_events(I.events,leadtruck);
		if (firstobject==IllegalSepID)
			firstobject=leadtruck->uniqueID.count;
	}
}

void	Persons3::make_events(info_event_ptr&	I,ItemBasePtr P)
{
}

void	Persons3::make_setval(EventVar& es)
{
	if (justscanning)
	{
		return;
	}
	{ int _v=es.Evaluate(); if (getenv("BOB_TRACE_SETVAL")) fprintf(stderr,"[setval] idx=%d val=0x%x was=0x%x\n",(int)es.index,(unsigned)_v,(unsigned)GetLoc(es.index)); SetLoc(es.index,_v); }
}

void	Persons3::make_string(string src,int len,TokenCode t)
{

	if (justscanning)
	{
		switch (t)
		{
			case T_comment:
			break;
			case T_name:
			break;
			case T_family:
			{
			}
			break;
		}
	}
}
Bool	Persons3::make_eventname(string src,int len,info_event&)
{
	return TRUE;
}
Bool	Persons3::make_agname(string src,int len,info_airgrp&)
{
	return TRUE;
}

void	Persons3::used_globref(int index)
{

}

void	Persons3::SetAngles (FormationItemPtr	newmob)
{

	if (newmob->formpos == 0)
		if ((int)(intptr_t)newmob->waypoint!=-1)
			if ((int)(intptr_t)newmob->waypoint->target!=-1 && !(newmob->waypoint->World.Y&0x40000000))
			{
				newmob->InterceptandRange (newmob->FindDesPos ());
				newmob->pitch= newmob->PitchIntercept;
				newmob->hdg	= newmob->HdgIntercept;
				if (newmob->roll == ANGLES_180Deg)
					newmob->roll = ANGLES_0Deg;
			}
			else
				logsetangles(newmob,newmob->waypoint->uniqueID.count);
		else
			logsetangles(newmob,newmob->uniqueID.count);
	else
		if (newmob->leader->pitch!=ANGLES_180Deg)
		{
			newmob->pitch = newmob->leader->pitch;
			newmob->hdg = newmob->leader->hdg;
			if (newmob->roll == ANGLES_180Deg)
				newmob->roll = ANGLES_0Deg;
		}
		else
			logsetangles(newmob,newmob->leader->uniqueID.count);
}
void	Persons3::SetAngles (AirStrucPtr	newac)
{

	if (newac->formpos == 0)
		if ((int)(intptr_t)newac->waypoint!=-1)
			if ((int)(intptr_t)newac->waypoint->target!=-1 && !(newac->waypoint->World.Y&0x40000000))
			{
				newac->InterceptandRange (newac->FindDesPos ());
				if (newac->PitchIntercept+ANGLES_10Deg>>ANGLES_20Deg)
					newac->pitch=ANGLES_0Deg;
				else
					newac->pitch= newac->PitchIntercept;
				newac->hdg	= newac->HdgIntercept;
				if (newac->roll == ANGLES_180Deg)
					newac->roll = ANGLES_0Deg;
			}
			else
				logsetangles(newac,newac->waypoint->uniqueID.count);
		else
			logsetangles(newac,newac->uniqueID.count);
	else
		if (newac->fly.leadflight->roll!=ANGLES_180Deg)
		{
			newac->pitch = newac->fly.leadflight->pitch;
			newac->hdg = newac->fly.leadflight->hdg;
			if (newac->roll == ANGLES_180Deg)
				newac->roll = ANGLES_0Deg;
		}
		else
			logsetangles(newac,newac->fly.leadflight->uniqueID.count);

	if (newac->vel_ == 0)
	{
		newac->fly.cpitch = ANGLES_0Deg;
	}else
	{
		newac->fly.cpitch = newac->pitch;
	}

}

COORDS3D*	Persons3::setfolloweroffset(FormationItemPtr	newmob)
{
	newmob->HdgIntercept=newmob->hdg;

	if (newmob->formpos != 0)
	{
		newmob->GetFollower_xyz ( newmob->formation);

			if (newmob->HdgIntercept!=newmob->hdg)
			{
			 	newmob->pitch=ANGLES_0Deg;
				newmob->hdg=newmob->HdgIntercept;
			}

		return (&newmob->despos);
	}else
	{
		return (NULL);
	}


}

COORDS3D*	Persons3::setfolloweroffset(AirStrucPtr	newac)
{
	COORDS3D	*despos;

	newac->HdgIntercept=newac->hdg;
	if (newac->formpos != 0)
	{
		if (	((newac->leader) && ((newac->leader->movecode == AUTO_TAKEOFF) || (newac->leader->movecode == AUTO_TRAININGTAKEOFF)))
			||	((newac->fly.leadflight) && ((newac->fly.leadflight->movecode == AUTO_TAKEOFF) || (newac->fly.leadflight->movecode == AUTO_TRAININGTAKEOFF)))	)
		{
			newac->pitch = newac->classtype->deckangle;
			newac->movecode=AUTO_TAKEOFF;
			newac->vel_ = 0;
			return (newac->PositionTakeOffWRTLeader ());
		}else
		{
			despos=newac->PositionWRTLeader();

				if (newac->hdg!=newac->HdgIntercept)
				{
					newac->hdg=newac->HdgIntercept;
					newac->pitch=ANGLES_0Deg;
				}
			return despos;
		}
	}else
	{
		if((newac->movecode==AUTO_TAKEOFF) || (newac->movecode==AUTO_TRAININGTAKEOFF))
		{
			newac->pitch = newac->classtype->deckangle;
			newac->roll = ANGLES_0Deg;
			newac->vel_ = 0;
			return NULL;
		}	
		else
		if (newac->fly.leadflight)
			return	newac->PositionWRTLeader();
		else
			return (NULL);
	}
}

void Persons3::setfollowerposition(AirStrucPtr it)
{
	if (it->fly.leadflight && it->fly.leadflight->pitch==ANGLES_180Deg)
	{
	 	logsetangles(it,it->fly.leadflight->uniqueID.count,followaccopy);
		return;
	}
	Coords3D* dp=setfolloweroffset(it);
	assert (dp);
	it->World=*dp;
	assert(it->fly.leadflight);
	if (it->fly.leadflight->World.Y&0x40000000)
		logworldcopy(it,it->fly.leadflight->uniqueID.count,TRUE);
	else
	 	AddToWorld(*it);
}
void Persons3::setfollowerposition(FormationItemPtr it)
{
	if (it->leader && it->leader->pitch==ANGLES_180Deg)
	{
	 	logsetangles(it,it->leader->uniqueID.count,followmobcopy);
		return;
	}
	it->World=*setfolloweroffset(it);
	assert(it->leader);
	if (it->leader->World.Y&0x40000000)
		logworldcopy(it,it->leader->uniqueID.count,TRUE);
	else
	 	AddToWorld(*it);
}

Bool Persons3::setposition( ItemBase* it, EventVal& pos, Bool addtoworld)
{
	UniqueID	rv=pos.EvalW(it->World);
#if defined(BOB_LINUX)
	bob_qmspawn_lastrv=(unsigned)rv;
#endif
	if ((rv) && (rv != IllegalSepID))
		logworldcopy(it,rv,pos,addtoworld);
	else
	{
		if (addtoworld)
			if (it->Status.size!=WayPointSize)
	 			AddToWorld(*it);
		int dy;
		if ((dy=it->World.Y) < 0)
		{
			it->World.Y =  Land_Scape.GetGroundLevel(it)
										- it->World.Y;
			if (dy<-600)
				return(FALSE);
			else
				return(TRUE);
		}
	}
	return (FALSE);

}
void		Persons3::setpointer(ItemBasePtr	*targitemptr,UniqueID	srcuid)
{
#if defined(BOB_LINUX)
	if (srcuid==IllegalSepID || srcuid==UID_NULL) { *targitemptr=NULL; return; }
#endif
	if ((*targitemptr=ConvertPtrUID(srcuid))==0)
		logpointercopy(targitemptr,srcuid);
}

UnresolvedUidNode**	Persons2::searchtree(UniqueID srcuid,UnresolvedUidNode **nextnode)
{
	UnresolvedUidNode		*currentnode,
							**currnodeptr=nextnode;

		while(*nextnode)
		{
			currnodeptr=nextnode;
			currentnode = *nextnode;

			if (srcuid == currentnode->uidattack)
				return(nextnode);

			if (srcuid < currentnode->uidattack)
				nextnode = &currentnode->less;
			else
				nextnode = &currentnode->more;

		}

		return(currnodeptr);
}

void	Persons3::adduidrequest(ItemBasePtr *trgitemptr,UniqueID srcuid)
{
	UnresolvedUidNode		*newnode = new UnresolvedUidNode;

	newnode->uidattack = srcuid;
	newnode->attackerptr = trgitemptr;
	newnode->request = ptrcopy;
	newnode->less = NULL;
	newnode->more = NULL;
	adduidrequest(newnode,srcuid);

}
void	Persons3::adduidrequest(ItemBasePtr trgitemptr,UniqueID srcuid,EventVal& pos,UILogType request)
{
	UnresolvedUidNode		*newnode = new UnresolvedUidNode;
	newnode->posexpr = pos;
	newnode->uidattack = srcuid;
	newnode->posptr = trgitemptr;
	newnode->request = request;
	newnode->less = NULL;
	newnode->more = NULL;
	adduidrequest(newnode,srcuid);


}
void	Persons3::adduidrequest(ItemBasePtr trgitemptr,UniqueID srcuid,UILogType request)
{
	UnresolvedUidNode		*newnode = new UnresolvedUidNode;

	newnode->uidattack = srcuid;
	newnode->posptr = trgitemptr;
	newnode->request = request;
	newnode->less = NULL;
	newnode->more = NULL;
	adduidrequest(newnode,srcuid);
}
extern int 	debugmaxcount;
void	Persons3::adduidrequest(UnresolvedUidNode *newnode,UniqueID srcuid)
{
	UnresolvedUidNode	  **foundnode, *thenode;
	assert (srcuid);
	assert (srcuid==newnode->uidattack);
	assert (srcuid<debugmaxcount || srcuid>SagBANDEND || srcuid<WayPointBANDEND);
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_PLAYERSQ") && srcuid>=SagBAND && srcuid<SagBANDEND && !ConvertPtrUID(srcuid))
	{	fprintf(stderr,"[psq] QUEUE sag uid=%x request=%d\n",(unsigned)srcuid,(int)newnode->request);
		void* bt[12]; int n=backtrace(bt,12); backtrace_symbols_fd(bt,n,2); }
#endif

	if (rootuidnode == NULL)
	{
		rootuidnode = newnode;
	}
	else
	{

		foundnode = searchtree(srcuid);
		thenode = *foundnode;

		if (srcuid == thenode->uidattack)
		{
			while (thenode->more && thenode->more->uidattack==srcuid)
				thenode=thenode->more;
			newnode->more = thenode->more;
			thenode->more = newnode;
			
		}
		else
		{

			if (srcuid < thenode->uidattack)
				thenode->less = newnode;
			else
				thenode->more = newnode;
		}
	}
}

void	Persons3::logpointercopy(ItemBasePtr *trgitemptr,UniqueID srcuid)
{
   
	adduidrequest(trgitemptr,srcuid);

	*trgitemptr=(ItemBasePtr)-1;

}
void	Persons3::logworldcopy(ItemBasePtr targitem,UniqueID srcUID,Bool	addwhenfilled)
{
	targitem->World.Y|=0x40000000;
	EventVal	tmp;
	UILogType	request = worldcopy;

	if (addwhenfilled)
		request = addworldcopy;
	if (srcUID==0)
		_Error.EmitSysErr("Asked for zero UID source");
	adduidrequest(targitem,srcUID,request);
}
void	Persons3::logworldcopy(ItemBasePtr targitem,UniqueID srcUID,EventVal& pos,Bool	addwhenfilled)
{
	targitem->World.Y|=0x40000000;
	UILogType	request = worldcopy;

	if (addwhenfilled)
		request = addworldcopy;
	if (srcUID==0)
		_Error.EmitSysErr("Asked for zero UID source");

	adduidrequest(targitem,srcUID,pos,request);
}

void	Persons3::logsetangles(AirStrucPtr targitem,UniqueID srcUID)
{
	logsetangles(targitem,srcUID,anglesaccopy);
}

void	Persons3::logsetangles(FormationItemPtr targitem,UniqueID srcUID,UILogType request)
{
	adduidrequest(targitem,srcUID,request);
}

void	Persons3::logUID(ItemBasePtr	selecteditem)
{
	UniqueID		theuid;

	theuid = selecteditem->uniqueID.count;

	assert(pItem[theuid]==NULL&&"UID already used!");
	assert(pItem[theuid]==0&&"Reused!");
	pItem[theuid] = selecteditem;
}

Bool	Persons3::useUID(ItemBasePtr	selecteditem)
{
	return useUID(selecteditem,selecteditem->uniqueID.count);
}

Bool	Persons3::useUID(ItemBasePtr	selecteditem,UniqueID theuid)
{

	UnresolvedUidNode			*swapnode, **foundnode, *thenode, *nextnode, **rightmostnode;
	Bool			finished = FALSE;
	ItemBasePtr		*attackerptr;
	UILogType	 	request;
	Bool	retval=FALSE;
	bool redodirect;
	while(!finished)
	{
		finished = TRUE;
		foundnode = searchtree(theuid);
		redodirect=false;
		thenode = *foundnode;
		Bool	skippedone;
		do{
			skippedone=FALSE;
			if (	thenode	&&	thenode->uidattack==theuid	)
			{
				if ( 	(	thenode->request==worldcopy
						||	thenode->request==addworldcopy
						)
					&&	(	selecteditem->World.Y&0x40000000
						||	(	selecteditem->Status.size==WAYPOINTSIZE
							&&	(int)(intptr_t)((WayPoint*)*selecteditem)->target==-1
					)	)	)
				{
					if (theuid<0)
					{
						redodirect=true;
					}
					else
					{
						foundnode=&foundnode[0]->more;
						thenode = *foundnode;
						skippedone=TRUE;
					}
				}
				else
				if	(	thenode->request==anglesaccopy
					||	thenode->request==anglesmobcopy
					||	thenode->request==followaccopy
					||	thenode->request==followmobcopy
					)
					if (	(	selecteditem==thenode->posptr
							&&	(int)(intptr_t)((FormationItem*)*selecteditem)->waypoint==-1
							)
						|| 	(	selecteditem!=thenode->posptr
							&&	(	(	selecteditem->Status.size==WAYPOINTSIZE
									&& 	(	(selecteditem->World.Y&0x40000000)
										||	(int)(intptr_t)(((WayPoint*)*selecteditem)->target)==-1
									)	)
								||	(	(selecteditem->Status.size==ITEMSIZE)
									&&	(selecteditem->World.Y&0x40000000)
									)
								||	(	(selecteditem->Status.size>=MOBILESIZE)
									&& (((MobileItem*)*selecteditem)->pitch==ANGLES_180Deg)
						)	)	)	)
					{
						if (theuid<0)
						{
							redodirect=true;
						}
						else
						{
							foundnode=&foundnode[0]->more;
							thenode = *foundnode;
							skippedone=TRUE;
						}
					}
			}
		}while (skippedone);

		if (thenode)
			if (thenode->uidattack == theuid)
			{
				finished = FALSE;

				if (redodirect)
				{
 					UnresolvedUidNode		*newnode = new UnresolvedUidNode;
					newnode->UnresolvedNodeData::operator=(*thenode);
					newnode->uidattack = UniqueID(GetLoc(-theuid));
					adduidrequest(newnode,newnode->uidattack);
				}
				else
				{

					retval=TRUE;
					request = thenode->request;

					switch (request)
					{
					case ptrcopy :
					{
						attackerptr = thenode->attackerptr;
						*attackerptr = selecteditem;
					}
					break;
					case followaccopy:
					{
						setfollowerposition((AirStrucPtr)*thenode->posptr);
					}
					break;
					case followmobcopy:
					{
						setfollowerposition((FormationItemPtr)*thenode->posptr);
					}
					break;
					case anglesaccopy:
					{
						SetAngles((AirStrucPtr)*thenode->posptr);
					}
					break;
					case anglesmobcopy:
					{
						SetAngles((FormationItem*)*thenode->posptr);
					}
					break;
					case worldcopy :
					case addworldcopy :
					{
						Coords3D	t;

						UniqueID rv=UID_Null;
						if (thenode->posexpr.complex)
							rv=thenode->posexpr.EvalW(t);
						else
							t=selecteditem->World;
						if (rv)
						{
							if (rv==thenode->uidattack)
								_Error.EmitSysErr("Forward reference fixup gone recursive!");
							if (rv<0)
								NOP;
							adduidrequest(thenode->posptr,rv,thenode->posexpr,request);
						}
						else
						{
							thenode->posptr->World.Y &=~0x40000000;
							thenode->posptr->World.X =
								thenode->posptr->World.X + t.X;
							thenode->posptr->World.Y =
								thenode->posptr->World.Y + t.Y;
							thenode->posptr->World.Z =
								thenode->posptr->World.Z + t.Z;

							if (request == addworldcopy)
								AddToWorld(*thenode->posptr);
						}
					}
					break;
					}
				}
			
				nextnode = thenode->more;

				if (thenode->less)
				{
					swapnode = thenode->less;

					rightmostnode = searchtree(theuid,&swapnode);

					(*rightmostnode)->more = nextnode;
				}
				else
				{
					swapnode = thenode->more;
				}

				*foundnode = swapnode;

				delete thenode;

			}
	}
	return retval;
}

Bool	Persons3::recurseanyoutstanding(UnresolvedUidNode* node)
{
	UniqueID	nextatt=node->uidattack;
	ItemBasePtr	B=ConvertPtrUID(nextatt);
	if (B)
		if (useUID(B,nextatt))
			return TRUE;
	if (node->less)
		if (recurseanyoutstanding(node->less))
			return TRUE;
	if (node->more)
		if (recurseanyoutstanding(node->more))
			return TRUE;
	return FALSE;
}

void	Persons3::RecurseDeRefGlobRefs(UnresolvedUidNode* node)
{
	node->posexpr.DeRefGlobRefs();
	if (node->less)
		RecurseDeRefGlobRefs(node->less);
	if (node->more)
		RecurseDeRefGlobRefs(node->more);
}

Bool	Persons3::anyoutstanding()
{
	if (rootuidnode!=NULL)
		RecurseDeRefGlobRefs(rootuidnode);

	while (rootuidnode!=NULL)
		if (!recurseanyoutstanding(rootuidnode))
			return TRUE;
	return FALSE;
}

void Persons3::InitGamePiece()
{
	int i; for (i=0;i<LOADEDBFS;i++)
		loadedBF[i]=FIL_NULL;

	if (_Replay.Playback)
	{
		Pack_PlayerSquad=_Replay.PlayerSquad;
		Pack_PlayerPos=_Replay.PlayerPos;
		MMC.playersquadron=_Replay.PlayerSquad;
		MMC.playeracnum=_Replay.PlayerPos;
	}
	else
	{
		Pack_PlayerSquad=MMC.playersquadron;
		Pack_PlayerPos=MMC.playeracnum;
	}
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] 3D load: player squadron %d aircraft %d (playback=%d)\n",(int)Pack_PlayerSquad,(int)Pack_PlayerPos,(int)_Replay.Playback);
	bob_mpx_init();
#endif

	for (i=0;i<MAXCALLNAMES;i++)
		callsignnamecount[i]=1;
    ClearGlobrefStaticVars();

	for (i=0;i<32;i++)
		usedevents[i]=0;
	mobileitem::MobileList=NULL;
	mobileitem::ACList=NULL;
	mobileitem::SAGList=NULL;
	TransientItem::TransientList=NULL;
	Art_Int.CleanUp();
	Manual_Pilot.ControlledAC2=NULL;
	pilotedaircraft=NULL;
			
}
void	Persons3::InitSubPiece()
{
	offsetinformationleaderflights=0;
	if (!justscanning)
	{
		prevSAGsquadron=NULL;
		firstobject=IllegalSepID;
		shapefield=new ShapeNumField;
		*shapefield=0;
	}
}
void Persons3::EndSubPiece()
{
	if (!justscanning)
	{
		FixWavesToLastRoute();

		AddPreLoadFXShapes();

		SHAPESTUFF.AddShapesToGlobList(shapefield);
		delete shapefield;
		shapefield=NULL;
	}
}
  
#if defined(BOB_LINUX)
static bool bob_is_flyable_pt(int pt)
{
	return (pt >= PT_BRIT_FLYABLE && pt <= PT_HURR_B)
		|| (pt >= PT_GER_FLYABLE  && pt <= PT_JU87);
}
#endif

void Persons3::FinishSetPiece()
{
	_Replay.DumpData("finish.txt");

	GR_TruckMoveCode=GROUND_TOGLOBREF;

	for (int p=0;p<Profile::MAX_PACKS;p++)
		Todays_Packages.ClearPack(p);
	Todays_Packages.hiwp=UID_NULL;

	if (_DPlay.Implemented)
	{
		if (_DPlay.Host)
		{
			_DPlay.SendBFieldsToPlayers(false);
			_DPlay.CommsStage[DPlay::STAGE_BFIELDS][0]=true;
		}

		if (_DPlay.GameType==DPlay::COMMSQUICKMISSION)
		{
			if (_DPlay.Joining)
			{
				_DPlay.SendIDRequest();
			}

			_DPlay.WaitForPlayersUniqueIDs();
		}
	}

	if (!_Replay.Playback)
		SENT_REQ=FALSE;
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_PLAYERSQ") && anyoutstanding())
	{	fprintf(stderr,"[psq] UNRESOLVED root uid=%x\n",(unsigned)rootuidnode->uidattack);
		struct Dump { static void walk(UnresolvedUidNode* n,int depth) { if (!n || depth>64) return;
			fprintf(stderr,"[psq]   node uid=%x request=%d resolves=%d band=%d\n",(unsigned)n->uidattack,(int)n->request,ConvertPtrUID(n->uidattack)?1:0,(int)Persons2::getbandfromUID(n->uidattack)); walk(n->less,depth+1); walk(n->more,depth+1); } };
		Dump::walk(rootuidnode,0);
		for (int pk=0;pk<Profile::MAX_PACKS;pk++) { Profile& P=Todays_Packages.pack[pk]; if (P.packagestatus==Profile::PS_SPARE) continue;
			for (int s=0;s<(int)(ULong)P.squadlist;s++) if ((unsigned)P[s].instance==(unsigned)rootuidnode->uidattack) fprintf(stderr,"[psq]   root uid is instance of pack %d sq %d status=%d method=%d takeoff=%d\n",pk,s,(int)P.packagestatus,(int)P.attackmethod,(int)P[s].takeofftime);
			if ((unsigned)P.packagetarget[0].currentid==(unsigned)rootuidnode->uidattack) fprintf(stderr,"[psq]   root uid is target0 of pack %d status=%d\n",pk,(int)P.packagestatus); }
		for (int pk=0;pk<Profile::MAX_PACKS;pk++) { Profile& P=Todays_Packages.pack[pk]; if (P.packagestatus==Profile::PS_SPARE) continue; int n=0;
			for (UniqueID u=P.route;u && n<200;n++) { info_waypoint* w=Persons2::ConvertPtrUID(u); if (!w) break; if (w->target.complex==NULL && (unsigned)w->target.Evaluate()==(unsigned)rootuidnode->uidattack) fprintf(stderr,"[psq]   route of pack %d (status=%d method=%d) wp %x targets root uid\n",pk,(int)P.packagestatus,(int)P.attackmethod,(unsigned)u); u=w->nextwp; } }
		fprintf(stderr,"[psq]   hipack=%d status=%d\n",(int)Todays_Packages.hipack,(int)Todays_Packages.pack[(int)Todays_Packages.hipack].packagestatus); }
#endif
	if (anyoutstanding())
	{
#if defined(BOB_LINUX)
		if (!getenv("BOB_UIDS_NOWPGUARD"))
		{
			struct Drop { static void walk(UnresolvedUidNode* n,int depth) { if (!n || depth>4096) return;
				fprintf(stderr,"[psq] WARNING: unresolved uid %x request=%d dropped (no 3-D group): pointer cleared / own position kept\n",(unsigned)n->uidattack,(int)n->request);
				if (n->request==ptrcopy && n->attackerptr) *n->attackerptr=NULL;
				walk(n->less,depth+1); walk(n->more,depth+1); } };
			Drop::walk(rootuidnode,0);
			fflush(stderr);
			rootuidnode=NULL;
		}
		else
#endif
		_Error.EmitSysErr("Unresolved UIDS! One is: %x",rootuidnode->uidattack);
	}

#if defined(BOB_LINUX)
	{ extern void bob_routes_apply(WorldStuff*); bob_routes_apply(myworld); }
	{ extern void bob_afg_mission_start(); bob_afg_mission_start(); }
#endif
	SagExpansionCounter::totalexpanded=0;
	SagExpansionCounter::highdemandrange=METRES2000;
	ExpandPilotedFlights();
#if defined(BOB_LINUX)
	if (bob_qm_scramble_loaded) { bob_qm_scramble_loaded=0; bob_hist_vector(); }
	if (getenv("BOB_QMSPAWN_EXIT")) { if (getenv("BOB_TRACE_QMSPAWN")) { for (int _k=0;_k<8;_k++) fprintf(stderr,"[qmspawn] scram[%d] squad=%u ac=%u alt=%u\n",_k,(unsigned)GR_Scram_Squad[_k],(unsigned)GR_Scram_AC[_k],(unsigned)GR_Scram_Alt[_k]); for (int _g=0;BFieldGlobalTable[_g].reference!=NULL;_g++) { int _v=Persons2::GetLoc(_g); if (_v==IllegalSepID || _v==0x3fff) fprintf(stderr,"[qmspawn] global[%d] = 0x%x\n",_g,(unsigned)_v); } for (int _k=0;_k<10;_k++) fprintf(stderr,"[qmspawn] packtarget[%d]=0x%x\n",_k,(unsigned)GR_Pack_Target[_k]); } fprintf(stderr,"[qmspawn] world built, exit\n"); fflush(stderr); _exit(0); }
	if (_DPlay.Implemented && _DPlay.GameType==DPlay::COMMSCAMPAIGN)
	{
		if (_DPlay.Joining)
			_DPlay.SendIDRequest();
		if (getenv("BOB_TRACE_DPLAY"))
		{
			ItemBasePtr _me = Persons2::ConvertPtrUID((UniqueID)_DPlay.AllocPacket[_DPlay.mySlot]);
			fprintf(stderr,"[mpcamp] 3D: my aircraft uid=%u deadtime=%d deaded=%d ac=%p seen=%p ghost=%p, waiting for the other players' aircraft ids\n",
			        (unsigned)_DPlay.AllocPacket[_DPlay.mySlot], _me ? (int)_me->Status.deadtime : -1, _me ? (int)_me->Status.deaded : -1,
			        (void*)_me, (void*)Persons2::PlayerSeenAC, (void*)Persons2::PlayerGhostAC);
			if (_me && getenv("BOB_WATCH_DEADTIME"))
				bob_watch_here((unsigned char*)&_me->Status + 1, 0x1f);
		}
		_DPlay.WaitForPlayersUniqueIDs();
	}
#endif
#if defined(BOB_LINUX)
	bool nonFlyable = Manual_Pilot.ControlledAC2
		&& !bob_is_flyable_pt(Manual_Pilot.ControlledAC2->classtype->planetext);
	bool noPlayer   = !Manual_Pilot.ControlledAC2;
	if (nonFlyable || noPlayer)
	{
		AirStrucPtr orig = Manual_Pilot.ControlledAC2;
		Nationality   plnat  = orig ? orig->nationality : (Nationality)0;
		UWord         plsquad = orig ? orig->fly.callname : 0xffff;
		AirStrucPtr sameSquad=NULL, sameSide=NULL, anyFly=NULL;
		for (AirStrucPtr Me = *AirStruc::ACList; Me; Me = *Me->nextmobile)
		{
			if (Me==orig || !bob_is_flyable_pt(Me->classtype->planetext))	continue;
			if (!anyFly)						anyFly=Me;
			if (Me->nationality==plnat)
			{
				if (!sameSide)					sameSide=Me;
				if (Me->fly.callname==plsquad && !sameSquad)	sameSquad=Me;
			}
		}
		AirStrucPtr sub = sameSquad ? sameSquad : sameSide ? sameSide : anyFly;
		if (getenv("BOB_TRACE_PLAYERSQ"))
			fprintf(stderr,"[psq] %s player (pt=%d squad %d nat %d); reassigning to %s AC pt=%d\n",
				noPlayer?"NO":"non-flyable",
				orig?(int)orig->classtype->planetext:-1,(int)plsquad,(int)plnat,
				sub?(sub==sameSquad?"same-squad":sub==sameSide?"same-side":"any"):"NONE",
				sub?(int)sub->classtype->planetext:-1);
		if (sub)
		{
			Manual_Pilot.Associate(sub,ManualPilot::MANUAL);
			SHAPE.SetPilotedAcAnim(sub);
		}
	}
#endif
		if (!Manual_Pilot.ControlledAC2)
			_Error.EmitSysErr("No player A/C set up on entering 3d!");

	if(Persons2::PlayerGhostAC==Persons2::PlayerSeenAC)
	{
		AirStrucPtr newac=new AirStruc;

		if (newac==NULL)
			_Error.SayAndQuit("could not create newac");

		DeleteModel(newac);
		newac->fly.pModel=NULL;

		Persons2::PlayerSeenAC=newac;
		newac=NULL;
		
	}

	Persons2::PlayerGhostAC=Manual_Pilot.ControlledAC2;

 	memcpy((char*)Persons2::PlayerSeenAC,(char*)Persons2::PlayerGhostAC,sizeof(AirStruc));

	Manual_Pilot.ControlledAC2=Persons2::PlayerSeenAC;

	Persons2::PlayerGhostAC->fly.pModel=NULL;

	Persons2::PlayerGhostAC->Anim=ANIM_NULL;

	Persons2::PlayerSeenAC->AddToList();
	
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_SEENAC"))
		fprintf(stderr,"[seenac] formpos=%d expandedsag=%d ac=%p ghost=%p\n",
			(int)Persons2::PlayerSeenAC->formpos,
			(int)(intptr_t)Persons2::PlayerSeenAC->fly.expandedsag,
			(void*)Persons2::PlayerSeenAC, (void*)Persons2::PlayerGhostAC);
#endif
	if(		(!Persons2::PlayerSeenAC->formpos)
		&&	(!Persons2::PlayerSeenAC->fly.expandedsag) 
		&&	(!Art_Int.Remove(Persons2::PlayerSeenAC))		)
	{
#if defined(BOB_LINUX)
		if (getenv("BOB_TRACE_SEENAC"))
			fprintf(stderr,"[seenac] Art_Int.Remove FAILED -- the seen aircraft is not in the AI list\n");
#endif
		_Error.SayAndQuit("Cant remove seenac");
	}

	myworld->RemoveFromWorld(Persons2::PlayerGhostAC);
	myworld->AddToWorld(Persons2::PlayerSeenAC);

	AirStrucPtr Me = *AirStruc::ACList;

	if (Me==Persons2::PlayerGhostAC)
	{
		AirStruc::ACList=*Me->nextmobile;
	}
	else
	{
		while (Me && Me->nextmobile!=Persons2::PlayerGhostAC)
		{
			Me=*Me->nextmobile;
		}

		if (Me)
		{
			Me->nextmobile=Me->nextmobile->nextmobile;
		}
		else
			_Error.SayAndQuit("cant remove ac from aclist");
	}
	
	pItem[Persons2::PlayerGhostAC->uniqueID.count]=NULL;

	logUID(Persons2::PlayerSeenAC);
	Squad_Diary.CreatePlayer(Persons2::PlayerSeenAC->ai.diaryptr);

}
void		Persons3::AddToWorld(ItemPtr	tmpitem)
{
	myworld->AddToWorld(tmpitem);
}

static char LW_letters[]=
{		 'A'-'A',
		 'B'-'A',
		 'C'-'A',
		 'D'-'A',
		 'E'-'A',
		 'F'-'A',
		 'G'-'A',

		 'H'-'A',
		 'K'-'A',
		 'L'-'A',
		 'V'-'A',

		 'L'-'A',

		 'M'-'A',
		 'N'-'A',
		 'P'-'A',
		 'W'-'A',

		 'Q'-'A',

		 'R'-'A',
		 'S'-'A',
		 'T'-'A',
		 'X'-'A',

		 'V'-'A',
		 'W'-'A',
		 'X'-'A',
		 'Y'-'A',
		 'Z'-'A',

};
void	AirStruc::SetLettering(int lettering)
{
	int l1,l2,l3,l4;
	int	pilotnum=lettering>>16;
	lettering&=0xffff;
	if (lettering>=64000)
		if (lettering>=64000+40*26)
		{
			l1=lettering%40;
			l2=((lettering/40)%40)+10;

			int flnum=pilotnum/4;
			int stnum=flnum/4;
			flnum=flnum%4;
			pilotnum=pilotnum%4;
			pilotnum=pilotnum+flnum*4+stnum*3*4+1;
			l3=pilotnum/10;
			if (l3==0)
				l3=36;
			else
				l3+=26;
			l4=(pilotnum%10)+26;
		}
		else
		{
			l1=lettering%40;
			l2=((lettering/40)%40);
			l3=pilotnum;
			l4=0;
		}
	else
	{
		l1=lettering%40;
		l2=((lettering/40)%40);
		l4=LW_letters[((lettering/1600)%40)];
		l3=pilotnum;
	}
	AircraftAnimData*	anim=Anim;
	anim->imagemapacid1 = l1;
	anim->imagemapacid2 = l2;
	anim->imagemapacid3 = l3;
	anim->imagemapacid4 = l4;
}
void	Persons3::ColourRulePlayerSquadron(AirStrucPtr	newac,FormationIndex formpos,UByte* s,int pilotmarking,UWord* damagetable)
{
	newac->weap.Weapons=s[COLS_BOMBS];
	{
		if (SHAPE.SetAnimData(newac,s[COLS_BOMBS])!=sizeof(AircraftAnimData))
			_Error.EmitSysErr("Animation not aircraft");
		AircraftAnimData*	anim=(AircraftAnimData*)newac->Anim;
		int i; for (i=0;i<QMD_OTHER-QMD_LEFTWINGOUT;i++)
			if (damagetable[QMD_OTHER-i]!=0xffff)
				*(&anim->OTHER-i)=damagetable[QMD_OTHER-i];
		int inwingpos,outwingpos;
		newac->SetLettering(pilotmarking);

	}
	if ((int)Pack_PlayerPos==-1)
	{
		Manual_Pilot.Associate(newac,ManualPilot::MANUAL);
#if defined(BOB_LINUX)
		if (getenv("BOB_TRACE_AGG"))
			fprintf(stderr, "[psq] player aircraft uid=%u GameType=%d (COMMSQUICKMISSION=%d) Implemented=%d mySlot=%d PackPlayerSquad=%d\n",
				(unsigned)newac->uniqueID.count, (int)_DPlay.GameType, (int)DPlay::COMMSQUICKMISSION, (int)_DPlay.Implemented, (int)_DPlay.mySlot, (int)Pack_PlayerSquad), fflush(stderr);
#endif

		if (_DPlay.Implemented && _DPlay.GameType>=DPlay::COMMSQUICKMISSION)
		{
			_DPlay.SendMyUniqueID((UWord)(newac->uniqueID.count));
			_DPlay.AllocPacket[_DPlay.mySlot]=(UWord)(newac->uniqueID.count);
			newac->uniqueID.commsmove=TRUE;
		}

		SHAPE.SetPilotedAcAnim(newac);
		Pack_PlayerPos--;
		if((newac->movecode==AUTO_TAKEOFF))
		{
			newac->movecode=AUTO_FOLLOWWP;
		}
		UpdateLog(newac,0,EventLog::TAKEOFF);
	}
	else
		Manual_Pilot.InitManualPilotSub(newac);
	Float	fuelchange=1.0;
	if (damagetable[QMD_FUELKILOS]!=0xffff)
	{
		int loadedfuel=newac->fly.fuel_content[0]+newac->fly.fuel_content[1]+newac->fly.fuel_content[2]+newac->fly.fuel_content[3];
		fuelchange=damagetable[QMD_FUELKILOS]*100000.0/loadedfuel;
	}
	if (damagetable[QMD_FUELPERCENT]!=0xffff)
		fuelchange=damagetable[QMD_FUELPERCENT]/100.0;
	if (fuelchange!=1.0)
	{
		newac->fly.fuel_content[0]*=fuelchange;
		newac->fly.fuel_content[1]*=fuelchange;
		newac->fly.fuel_content[2]*=fuelchange;
		newac->fly.fuel_content[3]*=fuelchange;
	}
}

void	Persons3::AddRoute(UniqueID	firstwp)
{
	RouteHdr	*tmp=new RouteHdr;
	tmp->next=myworld->routelist;
	myworld->routelist=tmp;
	tmp->waypoint=firstwp;
	tmp->numusers=0;
}


void	Persons3::FreeRoutes()
{
	RouteHdr*	tmphdr=myworld->routelist;
	myworld->routelist=NULL;
	while(tmphdr)
	{
		WayPointPtr	tmpwp=*ConvertPtrUID(tmphdr->waypoint);
		while(tmpwp)
		{
		 	WayPointPtr	tmpwp2=tmpwp->next;
			delete(tmpwp);
			tmpwp=tmpwp2;
		}
		RouteHdr*	tmphdr2=tmphdr->next;
		delete tmphdr;
		tmphdr=tmphdr2;
	}	
	ContourList::FreeList();

}


void	Persons3::FreeEvents()
{

}

void	Persons3::PreScanBF(FileNum f)
{
	LoadSubPiece(NULL,f,(int)LOADEDBFS-1,SCANNAMES);
}

void	Persons3::AddPreLoadFXShapes()
{
 	*shapefield|=SMOKE;
 	*shapefield|=EXPLO;
 	*shapefield|=BULLET;
 	*shapefield|=BSMKE;
 	*shapefield|=SMLFIR;
 	*shapefield|=FIRE;
 	*shapefield|=BEXP;
 	*shapefield|=RSMOKE;
 	*shapefield|=SDUST;
 	*shapefield|=BDUST;
 	*shapefield|=CANNON;
 	*shapefield|=SWAVE;
 	*shapefield|=SMKBIG;
 	*shapefield|=PLUME1;
 	*shapefield|=BULGND;
 	*shapefield|=BULWAT;
 	*shapefield|=DRTYX;
 	*shapefield|=MUSHY;
 	*shapefield|=SPLASH;
 	*shapefield|=GNDEXP;
 	*shapefield|=FIREB;
 	*shapefield|=PLUME2;
 	*shapefield|=FLASH;
 	*shapefield|=SMKSHP;

 	*shapefield|=SPARKY;
 	*shapefield|=SHCKWV;
 	*shapefield|=SMFLSH;
 	*shapefield|=ACBTS0;
 	*shapefield|=ACBTS1;
 	*shapefield|=ACBTS2;
 	*shapefield|=ACBTS3;
 	*shapefield|=DRTSHK;
 	*shapefield|=DEB5;
 	*shapefield|=VSFSMK;
 	*shapefield|=SBANKM;
 	*shapefield|=SMKMED;
 	*shapefield|=SMKDRK;
}

static float weights[]= {	 1.0,1.0,1.0,1.0,1.0,1.0,	0.5,0.6,0.3,	0.1	};	
void	Persons3::ExpandPilotedFlights()
{
	{int i; for (i=0;i<=PT_GER_NONFLY;i++)
		sagexpcounts[i].currenttriggerrange=(sagexpcounts[i].maxtriggerrange+sagexpcounts[i].mintriggerrange)/2;
	}
	MobileItem::currworld=myworld;
	int availablerealaircraft=384;
	int	i;
	for (i=0;i<PT_VEHICLES;i++)		availablerealaircraft-=instancesAC[i];
	instancesSAG[PT_GER_NONFLY]=instancesSAG[PT_DO17]+ instancesSAG[PT_JU88]+ instancesSAG[PT_HE111];
	for (i=0;i<=PT_GER_NONFLY;i++)
		sagexpcounts[i].SAGsoftype=instancesSAG[i];

	sagexpcounts[PT_GER_NONFLY].numavailable=44;
	for (i=0;i<PT_GER_NONFLY;i++)
		sagexpcounts[i].numavailable=24;

#if defined(BOB_LINUX)
	if (bob_mpx_on)
	{
		bool done[PT_GER_NONFLY+1] = {false};
		for (int n = 0; n < MAXPLAYERS; n++)
			if (bob_mpx_ac[n] && bob_mpx_ac[n]->uniqueID.count < SagBANDEND)
			{
				int t = bob_mpx_ac[n]->classtype->planetext;
				if (t >= 0 && t <= PT_GER_NONFLY && !done[t]) { done[t] = true; sagexpcounts[t].numavailable += 24; }
			}
		if (getenv("BOB_TRACE_DPLAY"))
			for (int n = 0; n < MAXPLAYERS; n++)
				if (bob_mpx_sq[n] >= 0) fprintf(stderr, "[mpcamp] seat of slot %d: squadron %d -> SAG %u%s\n", n, bob_mpx_sq[n],
					bob_mpx_ac[n] ? (unsigned)bob_mpx_ac[n]->uniqueID.count : 0u, bob_mpx_ac[n] == pilotedaircraft ? " (mine)" : "");
	}
	else
#endif
	if (pilotedaircraft && pilotedaircraft->uniqueID.count<SagBANDEND)
	{
		sagexpcounts[pilotedaircraft->classtype->planetext].numavailable+=24;	
	}
	for (i=0;i<=PT_GER_NONFLY;i++)
	{
		int is=instancesSAG[i]-sagexpcounts[i].numavailable;
		if (is<0)
		{
			sagexpcounts[i].numavailable+=is;
			instancesSAG[i]=0;
		}
		else
			instancesSAG[i]=is;
	}
	for (i=0;i<=PT_GER_NONFLY;i++)
		availablerealaircraft-=sagexpcounts[i].numavailable;	
	bool donesome;
	forever
	{
		float	stilltoallocate=0;
		for (i=0;i<PT_GER_NONFLY;i++)
			stilltoallocate+=instancesSAG[i]*weights[i];
	breakif(!stilltoallocate);
		donesome=false;
		float	rate=availablerealaircraft/stilltoallocate;
 		for (i=0;i<=PT_GER_NONFLY;i++)
		{
			int replace=instancesSAG[i]*weights[i]*rate+0.1;
			if (replace>availablerealaircraft)
				replace=availablerealaircraft;
			if (replace>instancesSAG[i])
				replace=instancesSAG[i];
			if (replace>0)
			{
				instancesSAG[i]-=replace;
				availablerealaircraft-=replace;
				sagexpcounts[i].numavailable+=replace;
				donesome=true;
			}
		}
	breakif(!donesome);
	}
	for (i=0;i<=PT_GER_NONFLY;i++)
	{
		sagexpcounts[i].numactive=0;
		if (sagexpcounts[i].numavailable)
		{
			sagexpcounts[i].basenum=Make3dAC(PlaneTypeSelect(i));
			AirStrucPtr currac=ConvertPtrUID(sagexpcounts[i].basenum);
			currac->currworld->AddToWorld(currac);
			sagexpcounts[i].reservedactive=0;
			int j; for (j=sagexpcounts[i].numavailable;--j;)
			{
				UniqueID newacuid=Make3dAC(PlaneTypeSelect(i));
				AirStrucPtr currac=ConvertPtrUID(newacuid);
				currac->currworld->AddToWorld(currac);

			}
		}
	}

	AirStrucPtr(MobileItem::ACList)->ClearUpAI();

#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_PLAYERSQ"))
		fprintf(stderr,"[psq] ExpandPilotedFlights: pilotedaircraft=%p uniqueID.count=%d SagBANDEND=%d gate=%d\n",
			(void*)pilotedaircraft, pilotedaircraft?(int)pilotedaircraft->uniqueID.count:-1, (int)SagBANDEND,
			(int)(pilotedaircraft && pilotedaircraft->uniqueID.count<SagBANDEND));
#endif
#if defined(BOB_LINUX)
	if (bob_mpx_on)
	{
		for (int n = 0; n < MAXPLAYERS; n++)
		{
			AirStrucPtr a = bob_mpx_ac[n];
			if (!a || a->uniqueID.count >= SagBANDEND || a->fly.expandedsag) continue;
			a->ExpandSag(true);
			bob_mpx_scatter(a);
			if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr, "[mpcamp] expanded slot %d's SAG %u -> leader %u\n", n, (unsigned)a->uniqueID.count,
				a->fly.expandedsag ? (unsigned)a->fly.expandedsag->uniqueID.count : 0u);
		}
	}
#endif
	if (pilotedaircraft && pilotedaircraft->uniqueID.count<SagBANDEND)
	{
#if defined(BOB_LINUX)
		AirStrucPtr leader = (bob_mpx_on && pilotedaircraft->fly.expandedsag) ? pilotedaircraft->fly.expandedsag : pilotedaircraft->ExpandSag(true);
		if(!bob_mpx_on && pilotedaircraft->fly.expandedsag->movecode == AUTO_COMBAT)
#else
		AirStrucPtr leader = pilotedaircraft->ExpandSag(true);
		if(pilotedaircraft->fly.expandedsag->movecode == AUTO_COMBAT)
#endif
			for(AirStrucPtr ld = pilotedaircraft->fly.expandedsag; ld; ld = ld->fly.nextflight)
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

		while (Pack_PlayerPos--)
		{
			if (leader->follower)
				leader=leader->Follower();
			else
				leader=leader->Leader()->fly.nextflight;
		}

		Manual_Pilot.Associate(leader,ManualPilot::MANUAL);
#if defined(BOB_LINUX)
		if (_DPlay.Implemented && _DPlay.GameType==DPlay::COMMSCAMPAIGN && !_DPlay.AllocPacket[_DPlay.mySlot])
		{
			_DPlay.SendMyUniqueID((UWord)(leader->uniqueID.count));
			_DPlay.AllocPacket[_DPlay.mySlot]=(UWord)(leader->uniqueID.count);
			if (!getenv("BOB_MPCAMP_NOCOMMSMOVE")) leader->uniqueID.commsmove=TRUE;
		}
#endif
		SHAPE.SetPilotedAcAnim(leader);
		UpdateLog(leader,0,EventLog::TAKEOFF);

	}
}

inline ShapeNum&	AirStruc::GetDrawShape()
{
	if (_DPlay.PlayerCreated && _DPlay.GameType < DPlay::COMMSQUICKMISSION)
		return classtype->commsVisible;

	return classtype->visible;
}

ShapeNum&	AirStruc::_GetDrawShape()
{
	return GetDrawShape();
}

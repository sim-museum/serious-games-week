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
extern	void	CheckE3();
#include	"WORLDINC.H"
#include	"MYMATH.H"
#include	"RANGES.H"
#include	"MYANGLES.H"
#include	"3DCOM.H"
	#define F_COMMON
	#define F_GRAFIX
	#define F_BATTLE
#include	"FILES.G"
#include	"MYTIME.H"
#include	"PERSONS2.H"
#include	"TRANSITE.H"
#include	"ENUMBITS.M"
#include	"LANDSCAP.H"
#include	"FLYMODEL.H"
#include	"MILES.H"
#include	"AAA.H"
#include	"AI.H"
#include	"SHPINSTR.H"
#include	"GLOBREFS.H"
#include	"RCHATTER.H"
#include "VIEWSEL.H"
#include "WINMOVE.H"
#include "MISSMAN2.H"
#include "SAGMOVE.H"
#include "SKY.H"
#include "MODEL.H"
#include "BOBHISTG.H"

#pragma  warning(disable:4355)
CON	LiveList::LiveList(WorldStuff* w):
	sleeplist(*this),sleeplistbackup(*this)
#pragma  warning(default:4355)
{
	WorldSearch world(w);
	ItemPtr i;
	LnchrType	ltype;
	while ((i=world.Next())!=NULL)
	{
		DOLAUNCHER_PTR d=(DOLAUNCHER_PTR)SHAPE.GetLauncherPos(i->shape,0);
		if (d)
		{
			ltype = LnchrType(d->lnchrtype & LT_MASK);
			if (ltype == LT_WEAPON)
			{
				MoveGunAnimData*	mgad = (MoveGunAnimData*)i->Anim;
				ltype = LnchrType(mgad->weaponlaunchers[0].LauncherType & LT_MASK);
			}

			if (ltype == LT_MOVEGUN)
				sleeplist+=i;
		}
	}
}

DES		AaaMainList::~AaaMainList()
{
	AaaSubList	*tmp,*tmp2;
	tmp=aaalist;
	do
	{
		tmp2=tmp->next;
		delete tmp;
		tmp=tmp2;
	}
	while (tmp!=aaalist);
}

bool AaaMainList::operator	+=(ItemPtr i)
{
AaaSubList	*sl=aaalist;
int	index;
bool retval = false;
	for (index=0;index<SUBLISTSIZE;index++)
		if (sl _[index]==NULL)
		{
			break;
		}
	if (index==SUBLISTSIZE && sl->next!=sl)
	do
	{
		sl=sl->next;
		for (index=0;index<SUBLISTSIZE;index++)
			if (sl _[index]==NULL)
			{
				aaalist=sl;
				break;
			}
	}	while	(sl!=aaalist);
	if (index!=SUBLISTSIZE)
	{
		index=(index+Math_Lib.rnd(SUBLISTSIZE-index));
		while (sl _[index])	index--;
	}
	else
	{
		sl=new AaaSubList;
		sl->next=aaalist->next;
		aaalist->next=sl;
		aaalist=sl;
		index=Math_Lib.rnd(SUBLISTSIZE);
	}
	sl _[index]=i;
	retval = true;
	return(retval);
}


bool AaaMainList::operator -=(ItemPtr i)
{
AaaSubList	*sl=aaalist;
int	index;
	for (index=0;index<SUBLISTSIZE;index++)
		if (sl _[index]==i)
		{
			break;
		}
	if (index==SUBLISTSIZE && sl->next!=sl)
	do
	{
		sl=sl->next;
		for (index=0;index<SUBLISTSIZE;index++)
			if (sl [0][index]==i)
			{
				aaalist=sl;
				break;
			}
	}	while	(sl!=aaalist);

	if (index!=SUBLISTSIZE)	
	{
		sl [0][index]=NULL;
		if (sl!=sl->next)
		{
			for (index=0;index<SUBLISTSIZE;index++)
				if (sl _[index])
					return(false);
			AaaSubList	*s2=sl;
			while (sl->next!=aaalist)
				sl=sl->next;
			sl->next=s2->next;
	 		delete s2;
			aaalist=sl;
			return(true);
		}
	}
	return(false);
}


enum	AaaGunTypes {
	AAA_HITSTATICS,
	AAA_ANTIAIRCRAFT,
	AAA_ANTIAIRCRAFTNOTSAG,
	AAA_ANTITANK,
	AAA_BARAGE,
	AAA_BARAGEGUN
};

struct	AaaParams
{
	AaaGunTypes				guntype;
	Nationality				nat;
	ANGLESInst					minhdg,hdgrange,
							minpitch,pitchrange;
	ANGLESInst					turnpersec;
	SLong					minalt,altrange,flatrange;
	SWord					reloadtime;
	ULong					muzzelvel;
	SLong					lifetime;
	ShapeNum				shapenum;
	AutoMoveCodeTypeSelect	movecode;
	FileNum					sfx;
	Bool					doinaccel;
};

#define	SPECIALLIFE	0x70000000


AaaParams	aaaguntypelist[]=
{

	{	AAA_ANTIAIRCRAFT, NAT_RAF,
		ANGLES_0Deg, ANGLES_FIDDLEMAX,		ANGLES_30Deg, ANGLES_90Deg,		ANGLES_90Deg,
		METRES500, METRES2000,				METRES2000,						10,
		7500000, 2*100,						BULLET, MOBILE_BULLET,			FIL_SFX_MACHINE_GUN_LOOP2,
		TRUE,
	},

	{	AAA_ANTIAIRCRAFT, NAT_RAF,
		ANGLES_0Deg, ANGLES_FIDDLEMAX,		ANGLES_30Deg, ANGLES_90Deg,		ANGLES_60Deg,
		METRES50, METRES2000,				METRES2000,						50,
		7500000, 5*100,						BULLET, MOBILE_BULLET,			FIL_SFX_MIG_CANNON_LOOP1,
		TRUE,
	},

	{	AAA_ANTIAIRCRAFT, NAT_RAF,
		ANGLES_0Deg, ANGLES_FIDDLEMAX,		ANGLES_30Deg, ANGLES_90Deg,		ANGLES_30Deg,
		METRES1500, METRES6000,				METRES6000,						300,
		7500000, SPECIALLIFE,				BFLAK, MOBILE_PUFFTRAVEL,		FIL_SFX_GUN_TANK2,
		TRUE,
	},

	{	AAA_ANTIAIRCRAFT, NAT_RAF,
		ANGLES_0Deg, ANGLES_FIDDLEMAX,		ANGLES_20Deg, ANGLES_90Deg,		ANGLES_30Deg,
		FT_2000, FT_18000,					METRES8000,						600,
		7500000, SPECIALLIFE,				BFLAK, MOBILE_PUFFTRAVEL,		FIL_SFX_GUN_TANK2,
		TRUE,
	},

	{	AAA_ANTIAIRCRAFT, NAT_RAF,
		ANGLES_0Deg, ANGLES_FIDDLEMAX,		ANGLES_30Deg, ANGLES_90Deg,		ANGLES_30Deg,
		METRES1500, METRES10KM,				METRES10KM,						1200,
		7500000, SPECIALLIFE,				BFLAK, MOBILE_PUFFTRAVEL,		FIL_SFX_GUN_TANK2,
		TRUE,
	},

	{	AAA_ANTIAIRCRAFT, NAT_RAF,
		ANGLES_0Deg, ANGLES_FIDDLEMAX,		ANGLES_30Deg, ANGLES_90Deg,		ANGLES_180Deg,
		FT_500, FT_2000,					METRES5000,						6000,
		5000000, SPECIALLIFE,				PAK, MOBILE_PAC,				FIL_NULL,
		TRUE,													
	},

	{	AAA_ANTIAIRCRAFTNOTSAG, NAT_LUF,
		-ANGLES_45Deg, ANGLES_90Deg,		-ANGLES_45Deg, ANGLES_90Deg,	ANGLES_45Deg,
		-METRES350, METRES700,				METRES500,						500,
		7470000, 100,						BULLET, MOBILE_BULLET,			FIL_SFX_MACHINE_GUN_BURST_TURRET,
		TRUE
	},

	{	AAA_ANTIAIRCRAFTNOTSAG, NAT_LUF,
		ANGLES_135Deg, ANGLES_90Deg,		-ANGLES_10Deg, ANGLES_90Deg,	ANGLES_45Deg,
		-METRES100, METRES500,				METRES500,						500,
		7470000, 100,						BULLET, MOBILE_BULLET,			FIL_SFX_MACHINE_GUN_BURST_TURRET,
		TRUE
	},

	{	AAA_ANTIAIRCRAFTNOTSAG, NAT_LUF,
		ANGLES_135Deg, ANGLES_90Deg,		-ANGLES_80Deg, ANGLES_90Deg,	ANGLES_45Deg,
		-METRES500, METRES600,				METRES500,						500,
		7470000, 100,						BULLET, MOBILE_BULLET,			FIL_SFX_MACHINE_GUN_BURST_TURRET,
		TRUE
	},

	{	AAA_ANTIAIRCRAFTNOTSAG, NAT_RAF,
		ANGLES_45Deg, ANGLES_270Deg,		-ANGLES_10Deg, ANGLES_90Deg,	ANGLES_45Deg,
		-METRES100, METRES500,				METRES500,						500,
		8110000, 100,						BULLET, MOBILE_BULLET,			FIL_SFX_MACHINE_GUN_BURST_FRONT_RAF,
		TRUE
	},

};

class	TrgListProc
{
public:
	AaaGunTypes type;
	AaaMainList::AaaSubList		*base,*base2;
	union
	{
		MobileItemPtr	last;
		AaaMainList::AaaSubList* start;
		AirStrucPtr*	aclist;
	};
	int	index;
	Nationality	nat;
	CON TrgListProc(AaaGunTypes t,Nationality n,AaaMainList::AaaSubList *s,AaaMainList::AaaSubList *s2)	{ReStart(t,n,s,s2);}
	void ReStart(AaaGunTypes t,Nationality n,AaaMainList::AaaSubList *s,AaaMainList::AaaSubList *s2);
	ItemPtr	Next();
};

void	TrgListProc::ReStart(AaaGunTypes t,Nationality n,AaaMainList::AaaSubList *s,AaaMainList::AaaSubList *s2)
{
	nat=n;
	index=0;
	type=t;
	switch (t)
	{
	case AAA_HITSTATICS:
		base=start=s;
		base2=s2;
		break;
	case AAA_ANTIAIRCRAFT:
	case AAA_ANTIAIRCRAFTNOTSAG:
		base2=base=NULL;
		last = mobileitem::ACList;
		break;
	case AAA_ANTITANK:
	case AAA_BARAGE:
	case AAA_BARAGEGUN:
		base2=base=NULL;
		last=mobileitem::MobileList;
		break;
	}
}

ItemPtr	TrgListProc::Next()
{
	ItemPtr retval=NULL;
	switch (type)
	{
	case AAA_HITSTATICS:
		{
			if (index==AaaMainList::SUBLISTSIZE)
			{
				if (base->next==start)
					if (base2)
					{
						start=base=base2;base2=NULL;
					}
					else
						return(NULL);
				index=0;
				base=base->next;
			}

			DOLAUNCHER_PTR dlp;
			while (		base[0][index]==NULL
					||	(	base[0][index]->Status.deadtime!=0
						||	( dlp=(DOLAUNCHER_PTR)SHAPE.GetLauncherPos((base[0][index])->shape,0),
							  dlp	?aaaguntypelist[dlp->lnchrtype-LT_MOVEGUN].nat==nat
									:TRUE
							)
				)		)
	   		{
				index++;
				if (index==AaaMainList::SUBLISTSIZE)
				{
					if (base->next==start)
					{
						if (base2)
						{
							start=base=base2;base2=NULL;
						}
						else
							return(NULL);
					}
					index=0;
					base=base->next;
				}
			}
			retval=base[0][index];
			index++;
		}
		break;
	case AAA_ANTIAIRCRAFT:
	{
		while(last)
		{
			AirStrucPtr ac = AirStrucPtr(last);
			if(		(!ac->Status.deadtime) && (ac->nationality != nat)
				&&	((!ac->fly.numinsag) || (!ac->fly.expandedsag))		)
				retval = last;

			if(last->nextmobile)
				last = last->nextmobile;
			else
			{
				if(!ac->fly.numinsag)
					last = mobileitem::SAGList;
				else
					return(NULL);
			}
			if(retval)
				return(retval);
		}
		break;
	}
	case AAA_ANTIAIRCRAFTNOTSAG:
	{
		while(last)
		{
			AirStrucPtr ac = AirStrucPtr(last);
			if(		(!ac->Status.deadtime) && (ac->nationality != nat)
				&&	(!ac->fly.numinsag)		)
				retval = last;

			if(last->nextmobile)
				last = last->nextmobile;
			else
			{
					return(NULL);
			}
			if(retval)
				return(retval);
		}
		break;
	}
	case AAA_ANTITANK:
	case AAA_BARAGE:
	case AAA_BARAGEGUN:
		{
			while (		last
					&&	(	last->nationality==nat
						||	last->Status.deadtime!=0
					)	)
				last=last->nextmobile;
			retval=last;
			if (last)
				last=last->nextmobile;
		}
		break;
	}
	return retval;
}


void	SleepList::Event()
{
	if (++aaaind==SUBLISTSIZE)
	{
		aaaind=0;
		aaalist=aaalist->next;
		if (aaalist==blockradio)
			blockradio=NULL;
	}
	ItemPtr eye=aaalist[0][aaaind];
	if( (eye) && (!eye->uniqueID.commsmove) && (!((eye == Persons2::PlayerSeenAC) && (_DPlay.Implemented))) ) 
	{
		AaaGunTypes guntype=AAA_ANTIAIRCRAFT;

		Nationality	nat=(Nationality)GR_NAT_ENEMY;
		int			range=METRES10KM;

		DOLAUNCHER_PTR d=(DOLAUNCHER_PTR)SHAPE.GetLauncherPos(eye->shape,0);
		if (d)
		{
			MoveGunAnimData*	mgad = (MoveGunAnimData*)eye->Anim;

			AaaParams* a = &aaaguntypelist[mgad->weaponlaunchers[0].LauncherType - LT_MOVEGUN];
			guntype=a->guntype;
			nat=a->nat;
			range = a->flatrange + HALFVISIBLERANGE;
			TrgListProc	tlp(guntype,nat,aaalist,Live_List.aaalist);
			ItemPtr trg=tlp.Next();
			while (trg)
			{
				Coords3D* trgpos=_DPlay.GetGoodACPosition(trg);

				if(		(Math_Lib.AbsSign(trgpos->X-eye->World.X) < range)
					&&	(Math_Lib.AbsSign(trgpos->Z-eye->World.Z) < range)	)
						{
							if (eye->World.Y == 0)
								eye->World.Y = Land_Scape.GetGroundLevel(eye->World);

							if (eye->Anim==NULL)
								SHAPE.SetAnimData(*eye);
							
							if(OKtoWakeAAA(eye, a->nat))
							{
								operator-=(eye);
								Live_List+=eye;
								Coords3D		weapoff;
								int				weapnum=0;
								ULong			mvel;
								UWord			mdelay,mburst;
								WeapAnimData*	weapanim=SHAPE.GetWeaponLauncher(eye,0,weapoff.X,weapoff.Y,weapoff.Z,mvel,mdelay,mburst,LT_MOVEGUN);
								if (weapanim)
									weapanim->LaunchTime=0;

							}
							return;
						}
				trg=tlp.Next();
			}
		}
	}
}

inline void	WarnSmallBore(MobileItem*weapitem,AirStruc*trg)
{
}

static void bob_fix_gunner_table()
{	static int done = 0;
	if (done || !bob_hist_guns()) return;
	done = 1;
	for (unsigned i = 0; i < sizeof(aaaguntypelist) / sizeof(aaaguntypelist[0]); i++)
		if (aaaguntypelist[i].guntype == AAA_ANTIAIRCRAFTNOTSAG)
			aaaguntypelist[i].muzzelvel = aaaguntypelist[i].nat == NAT_LUF ? 8110000 : 7470000; }

static int bob_gff_cnt[4];
static void bob_gff_print()
{	fprintf(stderr, "[gunff] fired=%d withheld=%d stopped=%d outofarc=%d\n", bob_gff_cnt[0], bob_gff_cnt[1], bob_gff_cnt[2], bob_gff_cnt[3]); }
void bob_gunner_note(int what)
{	static int reg = 0;
	if (!bob_trace_gunner()) return;
	if (!reg) { reg = 1; atexit(bob_gff_print); }
	bob_gff_cnt[what]++;
	if (((bob_gff_cnt[0] + bob_gff_cnt[1] + bob_gff_cnt[2] + bob_gff_cnt[3]) % 10) == 0) bob_gff_print(); }

int bob_gunner_blocked(AirStruc* shooter, long dx, long dy, long dz, int kind)
{	if (!bob_hist_guns() || !bob_gunner_checkfire()) return 0;
	const long double n2 = (long double)dx * dx + (long double)dy * dy + (long double)dz * dz;
	if (n2 <= 0.0L) return 0;
	for (MobileItemPtr mi = mobileitem::GetACList(); mi; mi = mi->nextmobile)
	{	if (mi->Status.size != AIRSTRUCSIZE) continue;
		AirStruc* o = (AirStruc*)mi;
		if (o == shooter || o->nationality != shooter->nationality || o->Status.deadtime) continue;
		const long double rx = (long double)o->World.X - shooter->World.X, ry = (long double)o->World.Y - shooter->World.Y, rz = (long double)o->World.Z - shooter->World.Z;
		const long double dot = rx * dx + ry * dy + rz * dz;
		if (dot <= 0.0L || dot * dot > 2.5e9L * n2) continue;
		const long double perp2n = (rx * rx + ry * ry + rz * rz) * n2 - dot * dot;
		long double lim = 0.01104601L * dot * dot;
		if (lim < 1.44e6L * n2) lim = 1.44e6L * n2;
		if (perp2n <= lim)
		{	bob_gunner_note(kind);
			return 1; }
	}
	return 0; }

int bob_gunner_blocked_ang(AirStruc* shooter, long hdg, long pitch, int kind)
{	Float sp, cp, sh, ch;
	Math_Lib.high_sin_cos(Angles(pitch), sp, cp);
	Math_Lib.high_sin_cos(Angles(hdg), sh, ch);
	return bob_gunner_blocked(shooter, long((long double)cp * sh * 1000.0L), long((long double)sp * 1000.0L), long((long double)cp * ch * 1000.0L), kind); }


void	LiveList::Event()
{
	bob_fix_gunner_table();

	if((Persons2::PlayerGhostAC->movecode == AUTO_TRAININGTAKEOFF) || (Persons2::PlayerGhostAC->movecode == AUTO_TRAININGLANDING))
		return;

	if (++aaaind==SUBLISTSIZE)
	{
		aaaind=0;
		aaalist=aaalist->next;
		sleeplist.Event();
		sleeplist.Event();
		sleeplist.Event();
	}
	int eventtime = 0;
	AaaSubList *list = aaalist;
	for(;;)
	{
		eventtime += Timer_Code.FRAMETIME * SUBLISTSIZE;
		list = list->next;
		if(list == aaalist)
			break;
	}

#if BOB_LINUX
	extern bool bdg_gunner_silenced(ItemPtr);
	static int s_trGun = -1; if (s_trGun < 0) s_trGun = getenv("BOB_TRACE_GUNNERS") ? 1 : 0;
	if (s_trGun && aaalist[0][aaaind] && aaalist[0][aaaind]->Status.size == AIRSTRUCSIZE)
	{	static unsigned seen[64]; static int ns = 0; bool f = true;
		for (int q = 0; q < ns; q++) if (seen[q] == aaalist[0][aaaind]->uniqueID.count) f = false;
		if (f && ns < 64) { seen[ns++] = aaalist[0][aaaind]->uniqueID.count;
			fprintf(stderr, "[gunners] LiveList: aircraft uid=0x%x has live turret guns\n", (unsigned)aaalist[0][aaaind]->uniqueID.count); } }
	if (aaalist[0][aaaind] && !bdg_gunner_silenced(aaalist[0][aaaind]))
#else
	if (aaalist[0][aaaind])
#endif
	{
		ItemPtr		weapitem=aaalist[0][aaaind];
		if (weapitem->World.Y==0)
			weapitem->World.Y=Land_Scape.GetGroundLevel(weapitem);
		Coords3D		weapoff;
		int				weapnum=0;
		ULong			mvel;
		UWord			mdelay,mburst;
		bool	targetting=false;
		WeapAnimData*	weapanim=SHAPE.GetWeaponLauncher(weapitem,weapnum,weapoff.X,weapoff.Y,weapoff.Z,mvel,mdelay,mburst,LT_MOVEGUN);
		if (weapanim)
		{
			if (!weapanim->target)
				if (weapanim->LaunchTime)
				{
					weapnum=weapanim->LaunchTime;
					weapanim=SHAPE.GetWeaponLauncher(weapitem,weapnum,weapoff.X,weapoff.Y,weapoff.Z,mvel,mdelay,mburst,LT_MOVEGUN);
					if (!weapanim)
					{
						weapnum=0;
						weapanim=SHAPE.GetWeaponLauncher(weapitem,weapnum,weapoff.X,weapoff.Y,weapoff.Z,mvel,mdelay,mburst,LT_MOVEGUN);
						weapanim->LaunchTime=0;
						targetting=true;
					}
				}

			AaaParams* 		aaaparams=&aaaguntypelist[weapanim->LauncherType-LT_MOVEGUN];
			Bool nothingthere=TRUE;

			if (	aaaparams->doinaccel 
				||	MobileItem::currworld->vp==NULL 
				|| !MobileItem::currworld->vp->Accel()
				)
			while (weapanim!=NULL)
			{
				if (weapanim->target)
				{
					targetting=true;
					nothingthere=FALSE;
					{
						int t = weapanim->LaunchTime - eventtime;
						if(t > 0)
							weapanim->LaunchTime = t;
						else
							weapanim->LaunchTime = 0;
					}
					ItemPtr	trg = *MobileItem::currworld->ConvertPtrUID((UniqueID)weapanim->target);
					SLong  Range;
					ANGLES HdgIntercept, PitchIntercept;
					ANGLES GlobHdgInt, GlobPitchInt;

					Coords3D Wtarg, Wgun;
					Coords3D Vtarg, Vgun;

					if(trg)
					{
						if (trg->Status.deadtime)
							weapanim->target=UID_Null;
						
						Wgun = weapoff;

						if(trg->Status.size < MOBILESIZE)
							SHAPE.GetLiveElementPos(0, trg, Wtarg.X, Wtarg.Y, Wtarg.Z);
						else
							Wtarg = trg->World;

						if(		(Wtarg.Y - Wgun.Y < aaaparams->minalt - METRES100)
							||	(Wtarg.Y - Wgun.Y > aaaparams->minalt + aaaparams->altrange + METRES100)	)
						{
							weapanim->target = UID_Null;
							trg = *MobileItem::currworld->ConvertPtrUID((UniqueID)weapanim->target);
						}
						else
						{
							Range = weapitem->Distance3D(&Wgun, &Wtarg);

							FP maxrange = aaaparams->flatrange;
							if(aaaparams->lifetime != SPECIALLIFE)
								maxrange = FP(aaaparams->lifetime) * FP(aaaparams->muzzelvel) * 0.0001;
							if(Range > maxrange)
							{
								weapanim->target = UID_Null;
								trg = *MobileItem::currworld->ConvertPtrUID((UniqueID)weapanim->target);
							}
						}
					}

					if(trg)
					{
						if(weapitem->Status.size < MOBILESIZE)
						{
							Vgun.X = 0;
							Vgun.Y = 0;
							Vgun.Z = 0;
						}
						else
						{
							MobileItemPtr tempmob = *weapitem;
							Vgun.X = tempmob->vel_x;
							Vgun.Y = tempmob->vel_y;
							Vgun.Z = tempmob->vel_z;

							if((weapitem->Status.size == AIRSTRUCSIZE) && (SWord(ANGLES(aaaparams->hdgrange)) <= ANGLES_180Deg))
							{
								FP dotprop =  FP(Vgun.X) * FP(Wtarg.X - Wgun.X)
											+ FP(Vgun.Y) * FP(Wtarg.Y - Wgun.Y)
											+ FP(Vgun.Z) * FP(Wtarg.Z - Wgun.Z);

								if(		((aaaparams->minhdg < ANGLES_0Deg) && (dotprop < 0))
									||	((aaaparams->minhdg > ANGLES_0Deg) && (dotprop > 0))	)
								{
									weapanim->target = UID_Null;
									trg = *MobileItem::currworld->ConvertPtrUID((UniqueID)weapanim->target);
								}
							}
						}

						if(trg)
							if(trg->Status.size < MOBILESIZE)
							{
								Vtarg.X = 0;
								Vtarg.Y = 0;
								Vtarg.Z = 0;
							}
							else
							{
								MobileItemPtr tempmob = *trg;
								Vtarg.X = tempmob->vel_x;
								Vtarg.Y = tempmob->vel_y;
								Vtarg.Z = tempmob->vel_z;
							}
					}

					if(trg)
					{
						FP dt = FP(Range) / FP(aaaparams->muzzelvel);
						FP aimdt = dt;
						if(weapitem->Status.size == AIRSTRUCSIZE)
						{
						}
						else 
							if((weapanim->LauncherType >= LT_BRIT_BOFORS) && (weapanim->LauncherType <= LT_BRIT_4_5IN))
								aimdt += Math_Lib.rnd(5) * 0.01;

						SLong vx, vy, vz;
						MissManCampSky().GetWind(Wgun.Y, vx, vy, vz);
						Vgun.X += vx;
						Vgun.Y += vy;
						Vgun.Z += vz;

						Wgun.X += Vgun.X * aimdt;
						Wgun.Y += Vgun.Y * aimdt;
						Wgun.Z += Vgun.Z * aimdt;

						MissManCampSky().GetWind(Wtarg.Y, vx, vy, vz);
						Vtarg.X += vx;
						Vtarg.Y += vy;
						Vtarg.Z += vz;

						Wtarg.X += Vtarg.X * aimdt;
						Wtarg.Y += Vtarg.Y * aimdt + (0.5 * 10.0 * 10e5) * dt * dt;
						Wtarg.Z += Vtarg.Z * aimdt;

						if(aaaparams->movecode == MOBILE_PAC)
						{
							Wtarg.X += (Vtarg.X * 75) * 1e-3;
							Wtarg.Y += (Vtarg.Y * 75) * 1e-3 + 15000;
							Wtarg.Z += (Vtarg.Z * 75) * 1e-3;
						}

						Math_Lib.HighIntercept(Wtarg.X - Wgun.X, Wtarg.Y - Wgun.Y, Wtarg.Z - Wgun.Z,
												Range, GlobHdgInt, GlobPitchInt);
						HdgIntercept   = GlobHdgInt;
						PitchIntercept = GlobPitchInt;
						dt = FP(Range) / FP(aaaparams->muzzelvel);

						if(weapitem->Status.size >= MOBILESIZE)
						{
							MobileItemPtr tempmob = *weapitem;
							HdgIntercept   -= tempmob->hdg;
							SWord sin, cos;
							Math_Lib.high_sin_cos(HdgIntercept, sin, cos);
							PitchIntercept -= MULSHSIN(tempmob->pitch, cos, ANGLES_SHIFT);

							if(		(weapitem->Status.size == AIRSTRUCSIZE)
								&&	( SWord(tempmob->roll) > ANGLES_1Deg)
								&&	(-SWord(tempmob->roll) > ANGLES_1Deg))
							{
								SWord hdgint   = SWord(HdgIntercept);
								SWord pitchint = SWord(PitchIntercept);
								SWord hdgintfor = hdgint;
								if((hdgint > ANGLES_90Deg) || (-hdgint > ANGLES_90Deg))
									hdgintfor += ANGLES_180Deg;
								Float sinr, cosr;
								Math_Lib.high_sin_cos(tempmob->roll, sinr, cosr);
								SWord newhdgint = hdgintfor * cosr - pitchint * sinr;
								if((hdgint > ANGLES_90Deg) || (-hdgint > ANGLES_90Deg))
									newhdgint += ANGLES_180Deg;
								HdgIntercept   = Angles(newhdgint);
								PitchIntercept = Angles(SWord(pitchint * cosr + hdgintfor * sinr));
							}
						}

						if(		(UWord(HdgIntercept   - aaaparams->minhdg)   < UWord(ANGLES(aaaparams->hdgrange)))
							&&	(UWord(PitchIntercept - aaaparams->minpitch) < UWord(ANGLES(aaaparams->pitchrange)))	)
						{
							int	turnper;
								
							turnper = ((ANGLES)aaaparams->turnpersec * eventtime) / 100;

							if(turnper > AbsAngle(HdgIntercept-(Angles)weapanim->hdg))
								weapanim->hdg = HdgIntercept;
							else
								weapanim->hdg+=(Angles)Math_Lib.UseSign((SWord)turnper,Math_Lib.GetSign(HdgIntercept-(Angles)weapanim->hdg));

							if(turnper > AbsAngle(PitchIntercept-(Angles)weapanim->pitch))
								weapanim->pitch = PitchIntercept;
							else
								weapanim->pitch+=(Angles)Math_Lib.UseSign((SWord)turnper,Math_Lib.GetSign(PitchIntercept-(Angles)weapanim->pitch));

							if((!weapanim->LaunchTime) && (weapanim->hdg == SWord(HdgIntercept)) && (weapanim->pitch == SWord(PitchIntercept))
								&& weapitem->Status.size == AIRSTRUCSIZE && bob_gunner_known(int(AirStrucPtr(weapitem)->classtype->visible))
								&& bob_gunner_blocked_ang((AirStruc*)weapitem, SWord(GlobHdgInt), SWord(GlobPitchInt), 1))
								weapanim->LaunchTime = 20;
							else
							if((!weapanim->LaunchTime) && (weapanim->hdg == SWord(HdgIntercept)) && (weapanim->pitch == SWord(PitchIntercept)))
							{
								if (weapitem->Status.size == AIRSTRUCSIZE)
								{
									SWord error = ((255 - AirStrucPtr(weapitem)->ai.combatskill) * 2) / 1;
									GlobHdgInt   += Angles((-1 + 2 * Math_Lib.rnd(2)) * error);
									GlobPitchInt += Angles((-1 + 2 * Math_Lib.rnd(2)) * error);
								}

								Float sin, cos;
								Math_Lib.high_sin_cos(GlobPitchInt, sin, cos);
								vy = aaaparams->muzzelvel * sin + Vgun.Y;
								FP vh = aaaparams->muzzelvel * cos;
								Math_Lib.high_sin_cos(GlobHdgInt, sin, cos);
								vx = vh * sin + Vgun.X;
								vz = vh * cos + Vgun.Z;

								SLong time = 10000 * dt;
								if(aaaparams->lifetime != SPECIALLIFE)
									time = aaaparams->lifetime;

								if (trg->Status.size==AIRSTRUCSIZE && weapitem->Status.size==FORMATIONSIZE)
									WarnSmallBore(*weapitem,*trg);

								_Miles.PlayOnce(aaaparams->sfx,weapitem);
								if (weapitem->Status.size == AIRSTRUCSIZE)
								{

									Trans_Obj.ClearWeaponChain((mobileitem*)weapitem);
									SLong nobullets = 2;
									if(AirStrucPtr(weapitem)->nationality == NAT_RAF)
										nobullets *= 4;
									SLong delaybetweenbullets = 4;
									const int gvis = int(AirStrucPtr(weapitem)->classtype->visible);
									const bool gk = bob_gunner_known(gvis) != 0;
									if (gk)
									{	nobullets = 8;
										delaybetweenbullets = 12; }
									if (bob_trace_guns())
									{	int np = 0; SLong qa, qb, qc; ULong qm; UWord qd, qe;
										while (np < 12 && SHAPE.GetWeaponLauncher(weapitem, np, qa, qb, qc, qm, qd, qe, LT_MOVEGUN)) np++;
										fprintf(stderr, "[gunr] t=%d uid=%x type=%d nat=%d pos=%d/%d lt=%d burst=%d dly=%d reload=%d stores=%d\n", bob_gun_now(), unsigned(weapitem->uniqueID.count), int(AirStrucPtr(weapitem)->classtype->visible), int(AirStrucPtr(weapitem)->nationality), int(weapnum), np, int(weapanim->LauncherType), int(nobullets), int(delaybetweenbullets), int(aaaparams->reloadtime), int(weapanim->LoadedStores)); }
									if (!(gk && weapanim->LoadedStores <= 0))
									Trans_Obj.LaunchSuperLauncher
									(
										weapitem,
										aaaparams->shapenum,
										time,
										aaaparams->movecode,
										weapoff,
										GlobHdgInt,
										GlobPitchInt,
										vx, vy, vz, aaaparams->muzzelvel, aaaparams->nat,
										weapnum,
										weapnum,
										delaybetweenbullets,
										nobullets,
										weapanim->LauncherType,
										*mobileitem::currworld
									);
								}
								else
								{
									Trans_Obj.LaunchUnguidedMissile
									(	weapitem,
										aaaparams->shapenum,
										time,
										aaaparams->movecode,
										weapoff,
										GlobHdgInt,
										GlobPitchInt,
										vx, vy, vz, aaaparams->muzzelvel, aaaparams->nat
									);
								}

								weapanim->LaunchTime=aaaparams->reloadtime;
								if (weapitem->Status.size == AIRSTRUCSIZE && bob_gunner_known(int(AirStrucPtr(weapitem)->classtype->visible)))
								{	const int gv = int(AirStrucPtr(weapitem)->classtype->visible), gn = bob_gunner_rounds(gv), gd = bob_gunner_drum(gv);
									const int left = int(weapanim->LoadedStores), burst = 8 * gn;
									weapanim->LaunchTime = 150;
									bob_gunner_note(0);
									if (left > 0)
									{	weapanim->LoadedStores -= gn;
										if (gd && (left / gd) > ((left - burst) / gd)) weapanim->LaunchTime = 400; }
								}
							}
#ifdef PRINT_AAA_TRACKING
static SLong tx = 0;
static SLong ty = 0;
static SLong gx = 0;
static SLong gy = 0;
PrintString(tx-1, ty-1,   "   ");
PrintString(tx-3, ty,   "       ");
PrintString(gx-1, gy-1, "   ");
PrintString(gx-2, gy,   " "    );
PrintString(gx+2, gy,       " ");
PrintString(gx-1, gy+1, "   ");

tx =  0 + (80 * SWord(HdgIntercept   - aaaparams->minhdg))   / SWord(ANGLES(aaaparams->hdgrange));
ty = 25 - (25 * SWord(PitchIntercept - aaaparams->minpitch)) / SWord(ANGLES(aaaparams->pitchrange));
PrintString(tx-1, ty-1,   "_|_");
PrintString(tx-3, ty,   "___O___");

gx =  0 + (80 * SWord(Angles(weapanim->hdg)   - aaaparams->minhdg))   / SWord(ANGLES(aaaparams->hdgrange));
gy = 25 - (25 * SWord(Angles(weapanim->pitch) - aaaparams->minpitch)) / SWord(ANGLES(aaaparams->pitchrange));
PrintString(gx-1, gy-1,  "-+-");
PrintString(gx-2, gy,   "+"    );
PrintString(gx+2, gy,       "+");
PrintString(gx-1, gy+1, "-+-");
#endif
						}
						else
						{	if (weapitem->Status.size == AIRSTRUCSIZE && bob_gunner_known(int(AirStrucPtr(weapitem)->classtype->visible))) bob_gunner_note(3);
							weapanim->target = UID_Null; }
					}
				}
				else
				{
					TrgListProc		targlist(aaaparams->guntype,aaaparams->nat,sleeplist.aaalist,aaalist);
					ItemPtr trg = targlist.Next();
					while (trg)
					{
						if(		(!trg->Status.deadtime)
							&&	(	(weapitem->Status.size == AIRSTRUCSIZE)
								||	(trg->Status.size != AIRSTRUCSIZE)
								||	(!AirStrucPtr(trg)->ai.attacker)	)	)
						{
							if(trg == Persons2::PlayerSeenAC)
								trg = Persons2::PlayerGhostAC;

							Coords3D* trgpos=_DPlay.GetGoodACPosition(trg);

							if (	(Math_Lib.AbsSign(trgpos->X-weapitem->World.X) < aaaparams->flatrange)
								&&	(Math_Lib.AbsSign(trgpos->Z-weapitem->World.Z) < aaaparams->flatrange)
								&&	(trgpos->Y > weapitem->World.Y + aaaparams->minalt)
								&&	(trgpos->Y < weapitem->World.Y + aaaparams->minalt + aaaparams->altrange)
								&& !((aaaparams->shapenum == BFLAK) && (trg->Status.size == AIRSTRUCSIZE) && (Art_Int.CountFormationSize(AirStrucPtr(trg)) < 6))	)
							{
								weapitem->InterceptandRange(trgpos);
								SWord hi = weapitem->HdgIntercept;
								SWord pi = weapitem->PitchIntercept;
								if(weapitem->Status.size >= MOBILESIZE)
								{
									MobileItemPtr mob = MobileItemPtr(weapitem);
									hi -= mob->hdg;
									pi -= mob->pitch;
								}
								hi = hi - SWord(ANGLES(aaaparams->minhdg));
								pi = pi - SWord(ANGLES(aaaparams->minpitch));
								if(		((hi > 0) && (hi < UWord(ANGLES(aaaparams->hdgrange))))
									||	(SWord(ANGLES(aaaparams->hdgrange)) == SWord(ANGLES_FIDDLEMAX))	)
									if((pi > 0) && (pi < UWord(ANGLES(aaaparams->pitchrange))))
									{
										nothingthere = FALSE;
										targetting = true;
										weapanim->target = trg->uniqueID.count;
										weapanim->hdg = aaaparams->minhdg + Angles(ANGLES(aaaparams->hdgrange) / 2);
										weapanim->pitch = aaaparams->minpitch + Angles(ANGLES(aaaparams->pitchrange) / 2);
										weapanim->LaunchTime = 0;
										break;
									}
							}
							else
							if (	(Math_Lib.AbsSign(trgpos->X-weapitem->World.X) < aaaparams->flatrange + HALFVISIBLERANGE)
								&&	(Math_Lib.AbsSign(trgpos->Z-weapitem->World.Z) < aaaparams->flatrange + HALFVISIBLERANGE)	)
									nothingthere=FALSE;
						}
						trg=targlist.Next();
					}
					trg=targlist.Next();
				}

				weapnum++;
				weapanim=SHAPE.GetWeaponLauncher(weapitem,weapnum,weapoff.X,weapoff.Y,weapoff.Z,mvel,mdelay,mburst,LT_MOVEGUN);
				if (weapanim)
					aaaparams = &aaaguntypelist[weapanim->LauncherType - LT_MOVEGUN];
			}
			if (nothingthere)
			{
				operator-=(weapitem);
				sleeplist+=weapitem;
				targetting=true;
			}
		}
		else
		{
			TrgListProc		targlist(AAA_ANTIAIRCRAFT,(Nationality)GR_NAT_ENEMY,NULL,NULL);
			ItemPtr	trg=targlist.Next();
			while (trg)
			{
				weapitem->InterceptandRange(trg);
				if (trg->Range< 4000000)
				{
					AaaMainList::operator -=(weapitem);
					sleeplist-=weapitem;
				}
				trg=targlist.Next();
			}
		}
		if (!targetting)
		{
			weapanim=SHAPE.GetWeaponLauncher(weapitem,0,weapoff.X,weapoff.Y,weapoff.Z,mvel,mdelay,mburst,LT_MOVEGUN);
			if (weapanim && !weapanim->target)
			{
				weapanim->LaunchTime++;
			}
		}
	}
}



void	TransObj::SeenFlak(TransientItemPtr transit)
{

}

void	LiveList::BackupSleepList()
{
	sleeplistbackup.aaaind=sleeplist.aaaind;
	AaaSubList	*slp,*slb,*sl;
	sl=sleeplist.aaalist;
	slp=NULL;
	slb=NULL;
	if (sleeplistbackup.aaalist)
	{
		slb=sleeplistbackup.aaalist;
		do{
			AaaSubList	*sl=slb->next;
			delete slb;
			slb=sl;
		}while(slb!=sleeplistbackup.aaalist);
	}
	if (sl)
	do{
		slb=new AaaSubList;
		*slb=*sl;
		sl=sl->next;
		if (!slp)
			sleeplistbackup.aaalist=slb;
		else
			slp->next=slb;
		slp=slb;
	}while (sl && sl!=sleeplist.aaalist);
	if (sl)
		slb->next=sleeplistbackup.aaalist;

}
int		LiveList::ArchiveLiveList(UWord* archive,int archivesize,int skipsize)
{
	int lastfullsize=0;
	AaaSubList* list=aaalist;
	int listind=0;
	if (list)
	do{
		if (!list[0][listind])
			if (skipsize)
				skipsize-=1;
			else
				if (lastfullsize==archivesize)
					return -lastfullsize;
				else
					archive[lastfullsize++]=0;
		else
		{
			ItemPtr weapitem=list[0][listind];
			Coords3D		weapoff;
			int				weapnum=0;
			ULong			mvel;
			UWord			mdelay,mburst;

			while (SHAPE.GetWeaponLauncher(weapitem,weapnum,weapoff.X,weapoff.Y,weapoff.Z,mvel,mdelay,mburst,LT_MOVEGUN))
				weapnum++;
			if (skipsize)
				skipsize-=weapnum+1;
			else
				if (lastfullsize+weapnum+1>archivesize)
					return (-lastfullsize);
				else
				{
					archive[lastfullsize++]=weapitem->uniqueID.count;
					WeapAnimData* w;
					weapnum=0;
					for(weapnum=0;((w=SHAPE.GetWeaponLauncher(weapitem,weapnum,weapoff.X,weapoff.Y,weapoff.Z,mvel,mdelay,mburst,LT_MOVEGUN))!=NULL);weapnum++)
						archive[lastfullsize++]=w->target;						
				}
		}
		listind++;
		if (listind==SUBLISTSIZE)
		{
			listind=0;
			list=list->next;

		}
	}while (list && (listind || list!= aaalist));
	return lastfullsize;
}
void	LiveList::RestoreSleepList()
{
	AaaSubList	*slp,*slb,*sl;
	sl=sleeplist.aaalist;
	if (sl)
	do{
		slb=sl->next;
		delete sl;
		sl=slb;
	}while (sl && sl!=sleeplist.aaalist);
	sl=aaalist;
	if (sl)
	do{
		slb=sl->next;
		delete sl;
		sl=slb;
	}while (sl && sl!=aaalist);
	aaalist=new AaaSubList;
	aaaind=0;

	sleeplist.aaaind=sleeplistbackup.aaaind;
	sl=sleeplistbackup.aaalist;
	slp=NULL;
	slb=NULL;
	if (sl==NULL)
	   sleeplist.aaalist=NULL;
	else
	do{
		slb=new AaaSubList;
		*slb=*sl;
		sl=sl->next;
		if (!slp)
			sleeplist.aaalist=slb;
		else
			slp->next=slb;
		slp=slb;
	}while (sl && sl!= sleeplistbackup.aaalist);
	if (sl)
		slb->next=sleeplist.aaalist;
}
void	LiveList::ApplyLiveList(UWord* archive,int archivesize)
{

	while (archivesize)
	{
		if (aaaind==0)
		{
			bool doit=true;
			if (aaalist[0].next==aaalist)
			{
				int check;
				for (check=0;check<SUBLISTSIZE;check++)
					breakif (aaalist[0][check]);
				if (check==SUBLISTSIZE)
					doit=false;
			}
			if (doit)
			{
				aaaind=0;
				AaaSubList* newlist=new AaaSubList;
				newlist->next=aaalist[0].next;
				aaalist[0].next=newlist;
				aaalist=newlist;
			}
		}

		ItemPtr weapitem;
		if (archive[0])
		{
			weapitem=*Persons2::ConvertPtrUID(UniqueID(archive++[0]));
			archivesize--;
			sleeplist-=weapitem;
			WeapAnimData* w;
			Coords3D		weapoff;
			int				weapnum=0;
			ULong			mvel;
			UWord			mdelay,mburst;
			while ((w=SHAPE.GetWeaponLauncher(weapitem,weapnum,weapoff.X,weapoff.Y,weapoff.Z,mvel,mdelay,mburst,LT_MOVEGUN))!=NULL)
			{
				w->target=UniqueID(archive++[0]);
				archivesize--;
				w->hdg=ANGLES_0Deg;
				w->pitch=ANGLES_45Deg;
				weapnum++;
			}
		}
		else
		{
			weapitem=NULL;
			archivesize--;
			archive++;
		}
		aaalist[0][aaaind]=weapitem;
		aaaind++;
		if (aaaind==SUBLISTSIZE)
			aaaind=0;
			
			
	}
}


bool SleepList::OKtoWakeAAA(ItemPtr item, Nationality nat)
{
	if(!item->SGT)
		return(true);

	if(Persons2::getbandfromUID(item->SGT) != AfFieldBAND)
		return(true);

	ItemPtr itemsgt = Persons2::ConvertPtrUID(item->SGT);

	for(int i = 0; i < Art_Int.ACARRAYSIZE; i++)
		if(Art_Int.ACArray[i])
		{
			AirStrucPtr as = Art_Int.ACArray[i];

			if(as->nationality == nat)
			{
				if(as->ai.homebase == itemsgt)
					if((as->movecode == AUTO_TAKEOFF) || (as->movecode == AUTO_LANDING))
						return(false);
			}
			else
				if(as->movecode == AUTO_BOMB)
					if(as->ai.unfriendly == itemsgt)
						return(false);
		}
	return(true);
}
	

void	shape::GetGunClip(	SLong	launcher,
							SWord&	minHdg,
							SWord&  arcHdg,
							SWord&	minPitch,
							SWord&	arcPitch	)
{
	AaaParams* a=&aaaguntypelist[launcher-LT_MOVEGUN];

	minHdg = ANGLES(a->minhdg);
	arcHdg = ANGLES(a->hdgrange);

	minPitch = ANGLES(a->minpitch);
	arcPitch = ANGLES(a->pitchrange);
}

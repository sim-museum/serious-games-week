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

#define	ANGLES_MATHABLE
#define F_GRAFIX
#define F_BATTLE
#include	"DOSDEFS.H"
#include	"WORLDINC.H"

#include	"WORLD.H"
#include	"MYERROR.H"


#include	"TRANSITE.H"
#include	"SHAPES.H"
#include	"MYANGLES.H"
#include	"LANDSCAP.H"
#include	"MYTIME.H"
#include	"COLLIDED.H"
#include	"MYMATH.H"
#include	"MILES.H"
#include	"3DCOM.H"
#include	"MISSMAN2.H"
#include	"VIEWSEL.H"
#include	"KEYTEST.H"
#include	"FLYMODEL.H"

#include	"PERSONS2.H"
#include	"FILES.G"
#include	"DEATHNUM.G"
#include "BITFIELD.H"
#include	"SAVEGAME.H"
#include	"BOBHISTG.H"
#include	"BOXCOL.H"
#include	"RANGES.H"
#include	"MYTIME.H"
#include	"SPEED.H"
#include	"MODINST.H"
#include	"MODEL.H"
#include	"3DCODE.H"
#include	"WINMOVE.H"
#include	"AI.H"
#include	"RCHATTER.H"
#include	"GLOBREFS.H"
#include	"SHAPENAM.H"
#include	"OVERLAY.H"

#include	"ANMRADIO.H"
#include	"ANIMMOVE.H"
#include	"TRANSXTR.H"
#include "AIRSTRUC.H"
#include	"SQDDIARY.H"
#include	"FASTMATH.H"
#include	"REPLAY.H"
#include	"MATRIX.H"
#include "MIGLAND.H"
int firstroll = NULL;
				;

TransObj Trans_Obj;
int	TransientItem::transcount=0;
extern void	CheckE3();


const	UWord	PARACHUTE_MASK = 0xFF00;
const	UWord	PARACHUTE_SHIFT = 8;
const	UWord	PARACHUTE_DEAD = 0xF0;
const	UWord	PARACHUTE_CHUTE_OPEN = 0x01;
const	UWord	PARACHUTE_CHUTE_FAILED = 0x02;
const	UWord	PARACHUTE_CHUTE_ESCAPED = 0x04;
const	UWord	PARACHUTE_PHASE_MASK = 0x00FF;
const	UWord	PARACHUTE_PHASE_1 = 127;
const	UWord	PARACHUTE_PHASE_2 = 0;
const	UWord	PARACHUTE_PHASE_3 = 1;
const	UWord	PARACHUTE_PHASE_4 = 2;
const	UWord	PARACHUTE_PHASE_5 = 0xFF;

const	int	desiredFPS = 10;


inline void	SetBitsOff(const ShapeNum theShape, animptr& oldaptr, animptr& newaptr, const int aoffset)
{
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(theShape);
	int				index = sdptr->DamageOffset;
	int				bitsend = SHAPE.GetAnimDataSize(theShape);

	while (index < bitsend)	newaptr[index++] = BS_DEAD;

	newaptr[aoffset] = oldaptr[aoffset];
	oldaptr[aoffset] = BS_DEAD;
}









inline int	WeaponID(int	lnchr)
{
	int	masked = lnchr & LT_MASK;
	if (masked == LT_ANYWEAPON)
	{
		if (lnchr == LT_AWCANNON)
			masked = LT_BULLET;
		else
			masked = LT_CANNON;
	}
	
	return masked;
}

TransObj::TransObj()
{
	TransToGoList=NULL;
	shootdelay = DefaultShootDelay;
	autobulletcount=0;
	transientcounter = 0;
	vapourcount = 0;
	fakeshootdelay = 0;

	StaticTrailCnt = 0;
	StaticTrailIndex = 0;
	trailcounter = 0;

	HitTheDeck = false;

	realFPS = 0;

	raidCount = 0;

	recycleTimer = 200;
}

TransObj::~TransObj()
{
	TransToGoList=NULL;
}

void	TransObj::Enter3D()
{
	raidCount = 0;

	BoxCol::SetTestState(false);
}

void	TransObj::SetViewPoint(MobileItem* vp,ViewPoint* vo)
{
	View_Point=vp;
	View_Object=vo;
}

void TransObj::AddTransientItemToWorld(TransientItemPtr transitem,WorldStuff& world)
{

	world.AddToWorld((itemptr)transitem);
}

void TransObj::AddTransientItemToDeadList(TransientItemPtr transitem, bool novapour)
{
	if (!transitem->isOwned && !transitem->isDeleted)
	{
		SLong	newlife = SHAPE.DetatchAllVapourStreams(transitem,400,novapour);
		if (newlife > 0)
			transitem->LaunchTime = newlife;
		else
		{
			if (transitem->Target && (transitem->Target->Status.size == TRANSIENTSIZE))
			{
				TransientItemPtr	theTarg = TransientItemPtr(transitem->Target);
				if (theTarg->Target == transitem)
				{
					theTarg->Target = NULL;
					transitem->Target = NULL;
				}
			}

			if (transitem->movecode == MOBILE_DODAMAGE)
			{
				if (SHAPESTUFF.GetShapePtr(transitem->shape)->AnimDataSize == MISSILEANIM)
				{
					MissileAnimData*	adptr = (MissileAnimData*) transitem->Anim;
					DeathTollLink*		pDToll = PORT_H2P(DeathTollLink*, adptr->lastmissile);

					if (adptr->hitstrength || adptr->frameno)
						delete pDToll;
					else
						INT3;

					adptr->lastmissile = NULL;
					adptr->pad = 1;
				}
			}


			transitem->movecode=MOBILE_NOPPILOT;
			transientcounter--;
			TransientItemPtr temp;
			transitem->transcount--;

			transitem->LaunchTime = 0x7FFFFFFF;
			transitem->TimeOfLaunch = 0xFFFFFFFF;
			transitem->isDeleted = 1;

			if (newlife)
				trailcounter--;

			if (View_Object && (View_Object->trackeditem2 == transitem))
				View_Object->trackeditem2 = NULL;

			_Miles.HaltItemSound(transitem);

			if (TransToGoList==NULL)
			{
				TransToGoList=*transitem;
			}
			else
			{

				temp=TransToGoList;

				for(;;)
				{
					if (temp==transitem)
					{
						return;
					}

					if (temp->nexttogo)
						temp = temp->nexttogo;
					else
					{
						temp->nexttogo = transitem;
						break;
					}
				}
			}

			transitem->nexttogo = NULL;
		}
	}
}

void TransObj::RemoveDeadListFromWorld()
{
#ifdef	DBGMEMTEST
	TransientItemPtr	tmpentry = TransientItem::TransientList;
	while (tmpentry)
	{
		DbgMemTest2(tmpentry);
		tmpentry->Anim.MemTest();
		tmpentry = tmpentry->nexttrans;
	}
#endif

	WorldStuff &world=*MobileItem::currworld;
	if (transientcounter>MaxTransients)	KillOldest();

	TransientItemPtr Ptr = TransientItem::TransientList;
	TransientItemPtr TempPtr = TransToGoList;
	TransientItemPtr NextToGo = NULL;

	TransientItemPtr remove = NULL;
	TransientItemPtr lastitem = NULL;
															
	while (TempPtr)
	{
		NextToGo = TempPtr->nexttogo;

		lastitem =
			remove = Ptr;

		while (remove!=TempPtr)
		{
			lastitem = remove;
			remove = remove->nexttrans;
		}

		if (lastitem==remove)
			Ptr = remove->nexttrans;
		else
		{
			lastitem->nexttrans = remove->nexttrans;
		}
		world.RemoveFromWorld((itemptr)remove);

		delete (remove);

		TempPtr = NextToGo;
	}

	TransientItem::TransientList = Ptr;

	TransToGoList=NULL;

#ifdef	DBGMEMTEST
	tmpentry = TransientItem::TransientList;
	while (tmpentry)
	{
		DbgMemTest2(tmpentry);
		tmpentry->Anim.MemTest();
		tmpentry = tmpentry->nexttrans;
	}
#endif
}

void TransObj::KillOldest()
{
	SLong	trans2kill = transientcounter - MaxTransients;

	while (trans2kill--)
	{
		TransientItemPtr tip;
		TransientItemPtr oldestdeletable;
		TransientItemPtr oldest;
		
		tip = oldestdeletable = oldest = TransientItem::TransientList;

		tip = tip->nexttrans;

		while (tip)
		{
			if (	!tip->isDeleted	&& !tip->isOwned
				&&	(tip->TimeOfLaunch < oldestdeletable->TimeOfLaunch)	)
			{
				oldest = tip;
				if (!tip->isArmed)
					oldestdeletable = tip;
			}

			tip = tip->nexttrans;
		}

		if (oldestdeletable == TransientItem::TransientList)
			break;
		else
			AddTransientItemToDeadList(oldestdeletable,true);
	}

	SHAPE.GenerateProbeTrails();
	SHAPE.KillVapourStreamDeadList();
}

int TransObj::CountTheTransients(TransientItemPtr trans)
{
	int counter=0;
	TransientItemPtr translist;
	translist=trans;

	while (translist!=NULL)
	{
		counter++;
		translist=translist->nexttrans;
	}

	translist=NULL;
	return(counter);
}
int TransObj::CountTheDeadTransients(TransientItemPtr trans)
{
	int counter=0;
	TransientItemPtr translist;
	translist=trans;

	while (translist!=NULL)
	{
		counter++;
		translist=translist->nexttogo;
	}

	translist=NULL;
	return(counter);
}

TransientItemPtr TransObj::DeleteTransientItem(TransientItemPtr translist)
{
	TransientItemPtr temp;
	temp = translist->nexttrans;

	delete translist;

	return(temp);
}
TransientItemPtr TransObj::DeleteTempTransientItem(TransientItemPtr translist)
{
	TransientItemPtr temp;

	temp = translist->nexttogo;

	return (temp);
}

void TransObj::DeleteAll()
{
	TransientItem::transcount=0;
	TransToGoList=NULL;
	shootdelay = DefaultShootDelay;
	autobulletcount=0;
	transientcounter = 0;
	trailcounter = 0;
}

int TransObj::GetRand()
{
	int retval;
	UWord temp;

	temp = Math_Lib.rnd(6);

	retval = temp + 1;

	return(retval);
}
extern	FastMath fastMath;
inline SLong F3DDistance(const SLong& a,const SLong& b,const SLong& c)
{
	SLong	dist;
	Float	fa = Float(a);
	Float	fb = Float(b);
	Float	fc = Float(c);

	fastMath.FloatToInt(&dist,fastMath.FastSqrt(float((fa*fa)+(fb*fb)+(fc*fc))));

	return dist;
}

inline Float F3DDistance(const Float& a,const Float& b,const Float& c)
{
	return fastMath.FastSqrt(float((a*a)+(b*b)+(c*c)));
}

inline	float	DistanceSquared(const SLong& a, const SLong& b, const SLong& c)
{
	float	fa = float(a);
	float	fb = float(b);
	float	fc = float(c);

	return fa*fa+fb*fb+fc*fc;
}

inline	bool	WithinRange(const SLong& a, const SLong& b, const SLong& c, const SLong& range)
{
	return bool(DistanceSquared(a,b,c)<(float(range)*float(range)));
}

void TransObj::MobileCarpetStrike(TransientItemPtr transit,WorldStuff& world)
{
	SLong	timeleft = transit->LaunchTime;
	
	if (timeleft > 0)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		timeleft = transit->TransRandom;
		timeleft -= Timer_Code.FRAMETIME;
		if (timeleft <= 0)
		{
			Coords3D hitcoords;
			Coords3D oldhitcoords;
			UByte	theArea;
			itemptr	hititem;
			int		gindex;
#ifndef NDEBUG
#ifdef CARPETTRACE
	UWord cw=GETFPCW();
	::AfxTrace("...strike 0x%x\n",transit);
	SETFPCW(cw);
#endif
#endif
			
			oldhitcoords = transit->World;
			transit->World.X += Math_Lib.rnd(2000) - 1000;
			transit->World.Z += Math_Lib.rnd(2000) - 1000;
			transit->World.Y = GetGroundLevel(transit,theArea) + METRES01;

			hititem=BoxCol::NineSectorCol(transit,hitcoords,gindex);
			if (!hititem)
			{
				hitcoords = transit->World;
				DoImpactGround(transit,hitcoords,theArea);
			}

			transit->World = oldhitcoords;
			transit->TransRandom = transit->TmpLaunchTime;
		}
		else
			transit->TransRandom = timeleft;

		if (transit->LaunchTime>0)	
			GAndFriction(transit,0);
	}
	else
		AddTransientItemToDeadList(transit);
}

void TransObj::MobileCrater(TransientItemPtr transit,WorldStuff&)
{
	SLong	timeleft = transit->LaunchTime;
	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		NoGravityAndFriction(transit,RetardedDrag);

		SLong	groundheight = GetGroundLevel(transit);
		if (transit->World.Y <= groundheight)
			transit->World.Y = groundheight;
	}
	else
		AddTransientItemToDeadList(transit);
}

void TransObj::MobileSink(TransientItemPtr transit,WorldStuff& worldptr)
{
	SLong	timeleft = transit->LaunchTime;

	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		SWord			roll,pitch;
		ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(transit->shape);
		SLong			size = sdptr->Size << 4;

		SWord	degreesperframe = (ANGLES_90Deg * Timer_Code.FRAMETIME)/400;
		SLong	ysinkperframe = (4960 * Timer_Code.FRAMETIME)/1000;

		pitch = transit->pitch;
		if (pitch < ANGLES_80Deg)
			pitch += degreesperframe;
		
		transit->pitch = Angles(pitch);
		transit->World.Y -= ysinkperframe;

		LaunchBubbles(transit,size,worldptr);
	}
	else
	{

		AddTransientItemToDeadList(transit);
	}
}

void TransObj::LaunchDummyExplosion(mobileitem input)
{
}

void TransObj::LaunchDitchEffect(mobileitem input,WorldStuff& worldptr)
{
}

void TransObj::LaunchCrater(mobileitem *input,WorldStuff &worldptr)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(input,CraterShape,3000,MOBILE_STATIONARY);

	if (newitem)
	{
		newitem->TimeOfLaunch -= 3000;

		newitem->TransRandom = 0;

		AddTransientItemToWorld(newitem,worldptr);
	}
}

void TransObj::PlayGunSound(mobileitem* launcher,WorldStuff& worldptr)
{
	FormationItemPtr flauncher = *launcher;

	if ((flauncher == Manual_Pilot.ControlledAC2) && !_Replay.Playback)
	{
		int	cptIndex = SHAPE.GetCockpitIndex();

		if (_Miles.StartShooting(flauncher->classtype->gunsnd[cptIndex],flauncher->classtype->gundelay,flauncher->classtype->gunfrequency))
			_Miles.PlayLooped(flauncher->classtype->gunsnd[cptIndex], (ItemBasePtr) launcher, 128, 0, FALSE);
	}
	else
	{
		_Miles.PlayOnce(flauncher->classtype->gunsnd[4], (ItemBasePtr) launcher);
	}
}

SWord	TransObj::DropOneBomb (mobileitem* launcher,WorldStuff& world)
{
	SWord	retval =-1;
	AirStrucPtr	ac = (AirStrucPtr) *launcher;
	SLong	timeleft = ac->weap.ShootDelay-Timer_Code.FRAMETIME;
	if (timeleft<0)
	{
		retval =0;

		WeapAnimData*	weapon;
		SLong			xpos, ypos, zpos;
		UByte			index;
		UWord			thisstore;
		ULong			mvel;
		UWord			mdelay = Timer_Code.FRAMETIME;
		UWord			mburst;
		UWord			weaponshape = BOMB;
		ShapeDescPtr	sdptr=SHAPESTUFF.GetShapePtr(ac->shape);

		if (SHAPESTUFF.GetShapeScale(sdptr) != SHP_GRP)
		{
			for (index = 0; index < MAX_WEAP_LAUNCHERS; index++)
			{
				weapon = SHAPE.GetWeaponLauncher(ac,index,xpos,ypos,zpos,mvel,mdelay,mburst,LT_BOMB,&weaponshape);
				if (weapon)
				{
					timeleft = mdelay;
					if (weapon->LoadedStores > 0)
					{
						retval = weapon->LoadedStores;
						if (weapon->stationshape)
						{
							sdptr = SHAPESTUFF.GetShapePtr(weapon->stationshape);
							weaponshape = sdptr->Type.shapenumber;
						}

						LaunchBombDrop((mobileitem*) ac,(ShapeNum)weaponshape,xpos,ypos,zpos,world);
						if ((	!Save_Data.gamedifficulty [GD_UNLIMITEDARM]
							||	ac!=Manual_Pilot.ControlledAC2
							||	ac->classtype->aerobaticfactor == AEROBATIC_LOW	)
							&& (!_DPlay.Implemented || (_DPlay.Implemented && ac!=Persons2::PlayerSeenAC)))
							weapon->LoadedStores--;

						if (weapon->LauncherType >= LT_BOMBB29)
							break;
					}
					else
					{
						if (ac == Manual_Pilot.ControlledAC2)
							_Miles.PlaySample (FIL_SFX_GUN_CLICK1, (ItemBasePtr) ac,80);
					}
				}
			}
		}
		else
		{

			Coords3D	pos;
			UWord		nodropped;

			weapon = SHAPE.GetSuperLauncher(ac,pos,mdelay,nodropped,LT_BOMB,&weaponshape);
			if (weapon)
			{
				timeleft = mdelay;
				if (weapon->LoadedStores > 0)
				{
					retval = weapon->LoadedStores;
					if (weapon->stationshape)
					{
						sdptr = SHAPESTUFF.GetShapePtr(weapon->stationshape);
						weaponshape = sdptr->Type.shapenumber;
					}

					LaunchSuperBomb(ac,(ShapeNum)weaponshape,pos,world);

					weapon->currGun++;
					weapon->LoadedStores--;
					if (!weapon->LoadedStores)
						SHAPE.AllBombsDropped(ac);
				}
			}
		}
	}

	ac->weap.ShootDelay = timeleft;
	return(retval);
}

void	TransObj::DropAllStores(mobileitem* ac,WorldStuff& world)
{
	DumpWeapons((AirStrucPtr)ac,world);

}

#if BOB_LINUX
static void bdg_disperse(SLong& vx, SLong& vy, SLong& vz, mobileitem* shooter, bool hand)
{
	static int on = -1;
	if (on < 0) { extern int rowan_bdg_int(const char*, int); on = rowan_bdg_int("Bullet_Dispersion", 0); }
	if (!on || !shooter)
		return;
	const double mx = double(vx - shooter->vel_x), my = double(vy - shooter->vel_y), mz = double(vz - shooter->vel_z);
	const double m = sqrt(mx*mx + my*my + mz*mz);
	if (m <= 0)
		return;
	static unsigned s_seed = 0x9e3779b9u;
	s_seed = s_seed * 1664525u + 1013904223u; const double u1 = (s_seed >> 8) * (1.0 / 16777216.0);
	s_seed = s_seed * 1664525u + 1013904223u; const double u2 = (s_seed >> 8) * (1.0 / 16777216.0);
	const double rmax = (hand ? 16.0 : 4.0) / 365.76;
	const double rr = rmax * sqrt(u1), th = 6.283185307179586 * u2;
	const double dx = mx / m, dy = my / m, dz = mz / m;
	double e1x = dz, e1y = 0.0, e1z = -dx, e1 = sqrt(e1x*e1x + e1z*e1z);
	if (e1 < 1e-6) { e1x = 1.0; e1z = 0.0; e1 = 1.0; }
	e1x /= e1; e1z /= e1;
	const double e2x = e1y*dz - e1z*dy, e2y = e1z*dx - e1x*dz, e2z = e1x*dy - e1y*dx;
	const double a = rr * cos(th) * m, b = rr * sin(th) * m;
	vx += SLong(a*e1x + b*e2x);
	vy += SLong(a*e1y + b*e2y);
	vz += SLong(a*e1z + b*e2z);
	if (getenv("BOB_TRACE_DISPERSION")) { static int n = 0; if ((n++ % 50) == 0)
		fprintf(stderr, "[dispersion] uid=0x%x %s gun: %.2f mrad off the line (max %.2f) = %.1f m at 366 m\n",
		        (unsigned)shooter->uniqueID.count, hand ? "hand" : "fixed", rr*1000.0, rmax*1000.0, rr*365.76); }
}
#endif

extern "C" void bob_sortie_fire(AirStrucPtr);
TransientItem* TransObj::LaunchOneGunBullet(mobileitem* launcher,SLong MuzVel,ShapeNum	weapshape,SLong xpos, SLong ypos, SLong zpos, WorldStuff& worldptr,const SWord& weapHdg, const SWord& weapPitch)
{
	TransientItem* newitem;

	newitem=LaunchUnguidedMissile(launcher,weapshape,LIFETIME_BULLET,MOBILE_BULLET);
	if (newitem)
	{
		SLong	temp;
		{ if (launcher && launcher->Status.size == AirStrucSize) bob_sortie_fire((AirStrucPtr)launcher); }

		newitem->nationality = Nationality(launcher->nationality);

		newitem->World.X = xpos;
		newitem->World.Y = ypos;
		newitem->World.Z = zpos;

		SLong	vx,vy,vz,vhori;

		if (	(launcher == Persons2::PlayerSeenAC)
			&&	!_Replay.Playback
			&&	!_DPlay.Implemented	)
		{
			((AirStrucPtr)launcher)->fly.pModel->CalcLauncherVel(MuzVel,vx,vy,vz, xpos, ypos, zpos);

			newitem->vel_x = vx;
			newitem->vel_y = vy;
			newitem->vel_z = vz;

			if (weapHdg || weapPitch)
			{
				newitem->hdg = Math_Lib.arctan(vx - launcher->vel_x, vz - launcher->vel_z);

				float	fvx = float(vx - launcher->vel_x);
				float	fvz = float(vz - launcher->vel_z);
				ULong	vhori;

				vhori = fastMath.DoubleToULong(Float(fastMath.FastSqrt(fvx*fvx+fvz*fvz)));

				newitem->pitch = Math_Lib.arctan(vy - launcher->vel_y, SLong(vhori));
			}
		}
		else
		{
			Float	sgx,sgy,sgz,sgh;
			Float	mVel = Float(MuzVel);	

			if (((AirStrucPtr)launcher)->fly.pModel->GetGunOri(sgx,sgy,sgz))
			{

				FPMATRIX		omat;
				FPMATRIX_PTR	obj_matrix = &omat;

				_matrix.generate2(	newitem->hdg,
									newitem->pitch,
									newitem->roll,
									obj_matrix		);

				_matrix.Transform(obj_matrix,sgx,sgy,sgz);

				sgx *= mVel;
				sgy *= mVel;
				sgz *= mVel;
			}
			else
			{

				Float	sin_hdg,cos_hdg;
				Float	sin_pitch,cos_pitch;

				Math_Lib.high_sin_cos(newitem->pitch,sin_pitch,cos_pitch);

				sgy = sin_pitch * mVel;
				sgh = cos_pitch * mVel;

				Math_Lib.high_sin_cos(newitem->hdg,sin_hdg,cos_hdg);

				sgx = sgh*sin_hdg;
				sgz = sgh*cos_hdg;
			}

			newitem->vel_x += sgx;
			newitem->vel_y += sgy;
			newitem->vel_z += sgz;

		}
#if BOB_LINUX
		bdg_disperse(newitem->vel_x, newitem->vel_y, newitem->vel_z, launcher, (weapHdg || weapPitch) != 0);
#endif

 		newitem->isArmed = 1;
		AddTransientItemToWorld(newitem,worldptr);
	}
	return newitem;
}

TransientItem* TransObj::LaunchManyGunBullets(	mobileitem* launcher,
												SLong		MuzVel,
												SWord		nobullets,
												SWord		bdelay,
												SWord		weapindex,
												SWord		weapindex2,
												ShapeNum	weapshape,
												SLong		xpos,
												SLong		ypos,
												SLong		zpos,
												WorldStuff& worldptr,
												SWord		theangle,
												SLong		lnchrtype,
												Bool		isArmed		)
{
	SLong	vel;
	SLong	vely, velx, velz;	
	SLong	temp;
	SWord	headgang = launcher->hdg;
	SWord	pitchang = launcher->pitch + theangle;

	Float	sin_ang,cos_ang;
	Coords3D	xyz;
	TransientItem*	newitem = NULL;

	AirStrucPtr AC = (AirStrucPtr)launcher;
	SWord bhdg, bpitch;
	AC->CalcBulletVel(MuzVel, xpos, ypos, zpos, velx, vely, velz);
	
	xyz.X = xpos;
	xyz.Y = ypos;
	xyz.Z = zpos;

	ClearWeaponChain(launcher);

	SLong	lifetime;
	AutoMoveCodeTypeSelect	movecode;

	switch (lnchrtype)
	{
	case LT_BULLET:
	case LT_CANNON:
	{
		if (nobullets > 1)
		{
			ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(launcher->shape);
			if (sdptr->AnimDataSize == AIRCRAFTANIM)
			{
				AircraftAnimData*	ladptr= (AircraftAnimData*) launcher->Anim;

				if (lnchrtype == LT_BULLET)
				{
					ladptr->gunshooting = 1;
					ladptr->cannonshooting = 0;
				}
				else
				{
					ladptr->gunshooting = 0;
					ladptr->cannonshooting = 1;
				}
			}
		}

		lifetime = LIFETIME_BULLET+Math_Lib.rnd(30)|3;
		movecode = MOBILE_BULLET;
		break;
	}
	case LT_ROCKET:
		lifetime = LIFETIME_ROCKET;
		movecode = MOBILE_ROCKET;
		break;
	case LT_NAPALM:
		break;
	case LT_BOMB:
		break;
	}

	newitem = LaunchSuperLauncher(	launcher,
									weapshape,
									LIFETIME_BULLET+Math_Lib.rnd(30)|3,
									MOBILE_BULLET,
									xyz,
									(Angles)headgang,
									(Angles)pitchang,
									velx,
									vely,
									velz,
									MuzVel,
									launcher->nationality,
									weapindex,
									weapindex2,
									bdelay,
									nobullets,
									lnchrtype,
									worldptr,
									isArmed);

	return(newitem);
}

void TransObj::LaunchMiniExplosion(mobileitem* launcher,WorldStuff& worldptr)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(launcher,MiniExplosionShape,100,MOBILE_STATIONARY);
	if (newitem)
	{
		newitem->World.Y += 400;
		if ((launcher->Status.size >= MovingSize) && (launcher->Status.size != TransientSize))
			newitem->Target = launcher;

		_Miles.PlaySample((FileNum) (FIL_SFX_EXPLOSION_OILDRUM1+Math_Lib.rnd(5)), newitem);
		AddTransientItemToWorld(newitem,worldptr);
	}
}

void	TransObj::LaunchDebris(mobileitem* launcher,ShapeNum shapeBase,SLong	randcnt, SLong maxbits, WorldStuff& worldptr, Bool nospin)
{
	if (desiredFPS <= realFPS)
	{
		TransientItem*	newitem;
		UWord	newhdg;
		SLong	vel;
		SLong	pitch;
		SLong	count;
		SLong	cntrand = maxbits / 2;
		UWord	pitchover,rollover;

		cntrand += Math_Lib.rnd(cntrand);

		if (launcher->Status.size == AirStrucSize)
			pitch = ANGLES_30Deg;
		else
			pitch = 0;

		UWord	shprand;

		for (count = 0; count < cntrand; count++)
		{
			shprand = Math_Lib.rnd(randcnt);
			newitem = SimplifiedSpriteLaunch(launcher,			
											(ShapeNum) (shapeBase + shprand),
											250,MOBILE_DEBRIS);
			if (newitem)
			{
				if ((newitem->shape >= DebrisStartShape) && (newitem->shape <= DebrisEndShape))
				{
					DebrisAnimData*	adptr = (DebrisAnimData*) newitem->Anim;
					adptr->frameno = Math_Lib.rnd(4);
				}
				else
				{
					if (	Anim_Control.SetPlayerAnim(newitem,ANIMATION_AARGH)
						&&	(Math_Lib.rnd() > 32767)	)
					{
						TroopAnimData*	adptr = (TroopAnimData*) newitem->Anim;
						adptr->BITSOFFFLAGS |= 1<<BF_ONFIRE;				
					}
				}

				newhdg = Math_Lib.rnd();

				vel = Math_Lib.rnd(300);
				newitem->hdg = (Angles) newhdg;			
				newitem->pitch = Angles(ANGLES_30Deg + Math_Lib.rnd(pitch));
 				newitem->vel_ = vel*1000;
				newitem->CalcVels();

				if (!nospin)
				{
					newitem->TransRandom = Math_Lib.rnd();
				}

				AddTransientItemToWorld(newitem,worldptr);
			}
		}
	}
}

void	TransObj::LaunchFire(mobileitem* launcher,WorldStuff& worldptr)
{
	TransientItem*	newitem;
	newitem = SimplifiedSpriteLaunch(	launcher,
										LargeFireShape,
										LIFETIME_GROUNDEXP,MOBILE_GROUNDEXP);
	if (newitem)
	{
		MoveGunAnimData*	adptr = (MoveGunAnimData*)newitem->Anim;
		WeapAnimData*		weapon = (WeapAnimData*) &adptr->weaponlaunchers[0];

		SHAPE.InitTrailFields((UByteP)weapon,0,32000,LT_FUEL);

		LaunchVapourStream((UByteP)weapon,LargeFireShape,0,1000,64);

		newitem->TransRandom = SmokeLaunchDelay;

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::LaunchTroops(	item*		launcher,
								ShapeNum	troopshape,
								Coords3D	realpos,
								WorldStuff& worldptr,
								SByte		maxtroops	)
{
	{
		if (maxtroops)
		{
			SLong	realmaxtroops = maxtroops;
			if (realmaxtroops > 16)	realmaxtroops = 16;

			if (desiredFPS > realFPS)
				realmaxtroops >>= 1;

			maxtroops = realmaxtroops/2;
			maxtroops += Math_Lib.rnd(maxtroops);
			if (maxtroops)
			{
				TransientItem*	newitem;
				SWord			count;
				SLong			xpos, ypos, zpos,dist;
				SWord			thehdg;
				ShapeDescPtr	sdptr;
				ShapeNum		newshp;
				animptr			adptrtmp;
				TroopAnimData*	adptr;
				MinAnimData*	mad;
				SLong			dx,dy,dz;
				SLong			mindist = 10000000;
				Coords3D		placelist[64];
				SLong			placecnt = 0;
				Bool			dim = TRUE;
				SWord			randindex;

				sdptr = SHAPESTUFF.GetShapePtr(launcher->shape);
				adptrtmp = launcher->Anim;

				if (SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP)
				{
					UByteP		instr_ptr;
					instr_ptr = (UByteP )sdptr + sdptr->liveshpref;

					while (SHAPE.GetGroupElement(instr_ptr,newshp,xpos,ypos,zpos))
					{
						mad = (MinAnimData*) adptrtmp;
						if (mad->itemstate == ALIVE)
						{
							dx = xpos + launcher->World.X;
							dy = ypos + launcher->World.Y;
							dz = zpos + launcher->World.Z;
							if ((realpos.X != dx) && (realpos.Z != dz))
							{
								dx -= realpos.X;
								dy -= realpos.Y;
								dz -= realpos.Z;

								dist = Math_Lib.distance3d(dx,dy,dz);
								if (dist < mindist)
								{
									mindist = dist;
									placelist[placecnt].X = xpos + launcher->World.X;
									placelist[placecnt].Y = ypos + launcher->World.Y;
									placelist[placecnt++].Z = zpos + launcher->World.Z;
								}
							}
						}

						adptrtmp += SHAPE.GetElementAnimOffset(newshp);
					}
				}
				else
				{
					Coords3D	oldpos = launcher->World;
					ItemPtr		nearestItm;

					launcher->World = realpos;
					nearestItm = Three_Dee.NearestAliveThing(launcher);
					launcher->World = oldpos;

					if (nearestItm)
					{
						placelist[placecnt].X = nearestItm->World.X;
						placelist[placecnt].Y = nearestItm->World.Y;
						placelist[placecnt++].Z = nearestItm->World.Z;
					}
				}

				if (placecnt)
				{
					SWord	randindex;

					placecnt--;
					dim = FALSE;
				}

				PointBlokes(launcher,troopshape,realpos,maxtroops,placelist,placecnt);
			}
		}
	}
}

#if defined(BOB_LINUX)
extern "C" int bob_death_via;
#endif
void	TransObj::LaunchParachute(mobileitem* launcher,Coords3D& pos, SWord relpos, WorldStuff& worldptr, bool trackthis)
{
	UByteP		canopyPtr = NULL;
	UByte		canopyVal = BS_DEAD;
	AircraftAnimData*	acadptr = NULL;
	AirStrucPtr	ac = NULL;
	if (SHAPESTUFF.GetShapePtr(launcher->shape)->AnimDataSize == AIRCRAFTANIM)
	{
		acadptr = (AircraftAnimData *) launcher->Anim;
		canopyVal = acadptr->CANOPY;
		canopyPtr = &acadptr->CANOPY;
	}
	
	Squad_Diary.SetAC(launcher,launcher->Anim);
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_BAILOUT")) { static int n = 0; static unsigned seen[256]; static int nseen = 0; n++;
		bool first = true; for (int q = 0; q < nseen; q++) if (seen[q] == launcher->uniqueID.count) first = false;
		if (first && nseen < 256) seen[nseen++] = launcher->uniqueID.count;
		if (first)
		fprintf(stderr, "[bailout] LaunchParachute call #%d: uid=0x%x detailed=%d canopy=%d -> %s\n", n,
		        (unsigned)launcher->uniqueID.count, acadptr ? 1 : 0, (int)canopyVal, canopyVal == BS_DEAD ? "bails out" : "STUCK (canopy on)"); }
#endif
	if (canopyVal == BS_DEAD)
	{
		if (launcher->Status.size == AIRSTRUCSIZE)
		{
			ac = (AirStrucPtr)*launcher;
			if (!ac->uniqueID.commsmove)
				ac->ai.radiosilent = TRUE;

			if (!ac->weap.Ejected)
			{
				int	totalpilots = SHAPE.GetTotalPilots(launcher->shape);
				if (!totalpilots)	totalpilots = 1;

				ac->weap.Ejected = TRUE;

				ac->ai.diaryptr->AddEjected(ac,totalpilots);
			}
		}

		TransientItem*	newitem;

		if (acadptr)
	 		acadptr->ejected = 1;

		SLong	launchTime;
		if (launcher == Persons2::PlayerSeenAC)
		{
			Persons2::PlayerSeenAC->fly.pModel->Blood = 1;
			launchTime = 12000;
		}
		else
		{
			if (transientcounter < MaxTransients)
				launchTime = 1000 + (((MaxTransients-transientcounter)*11000)/MaxTransients);
			else
				launchTime = 1000;
		}

		newitem = SimplifiedSpriteLaunch(launcher,BLOKE,launchTime,MOBILE_PARACHUTE);
		if (newitem)
		{
			TroopAnimData*	adptr = (TroopAnimData*)newitem->Anim;
			adptr->skydiving = 1;
			if (launcher->nationality == NAT_RAF)
				adptr->stripno = CLOTHING_RAFPILOT;
			else
				adptr->stripno = CLOTHING_LWPILOT;

			adptr->BITSOFFFLAGS |= 1<<BF_PARACHUTE;
			
			Anim_Control.SetPlayerAnim(newitem,ANIMATION_DIVE);

			newitem->World = pos;
			if (trackthis)
			{
#if defined(BOB_LINUX)
				bob_death_via = 1;
#endif
				Manual_Pilot.DeathSequenceOverride(AirStrucPtr(launcher),AUTO_DEATHSEQUENCE);

				if (launcher == Manual_Pilot.ControlledAC2)
				{

					View_Object->SetToParachuteView((mobileitem*)newitem);
					Manual_Pilot.controlmode=ManualPilot::PILOTDEAD;

					_Miles.PlayFlyAway(launcher);

					_Miles.SequenceAudible(FIL_MUSIC_PARACHUTE);
				}
				else
				{
					if (launcher->nationality != Manual_Pilot.ControlledAC2->nationality)
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_ENEMYEJECT, MSG_EJECTREPLY, launcher , launcher, Manual_Pilot.ControlledAC2));
					else
					{
						AirStrucPtr	buddy;
						if (((AirStrucPtr)launcher)->PlayerInGroup())
						{
							buddy = Manual_Pilot.ControlledAC2->FindBuddy();
							if (buddy)
								_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_EJECTREPLY, MSG_EJECTREPLY, buddy , launcher, Manual_Pilot.ControlledAC2));
						}
					}
				}
			}

			newitem->isOwned = 1;

			{

				newitem->vel_x = launcher->vel_x;
				newitem->vel_y = launcher->vel_y;
				newitem->vel_z = launcher->vel_z;

				SWord	angHdg = (Math_Lib.rnd() * ANGLES_45Deg)/ANGLES_180Deg;
				if (angHdg >= 0)
					angHdg -= ANGLES_22Deg;
				else
					angHdg += ANGLES_22Deg;

				newitem->hdg = Angles(launcher->hdg + ANGLES_90Deg + angHdg);

				const	Float	parachute_vel = 25000.;
				Float	sin_ang, cos_ang;
				Float	pvx,pvz;
				SLong	pvy;

				Math_Lib.high_sin_cos(newitem->hdg,sin_ang,cos_ang);

				pvx = parachute_vel*sin_ang;
				pvz = parachute_vel*cos_ang;
				if (relpos > 0)
					pvy = 5000;
				else
					pvy = -5000;

				newitem->vel_x += SLong(pvx);
				newitem->vel_y += pvy;
				newitem->vel_z += SLong(pvz);
				newitem->vel_ = 25000;

				newitem->pitch = launcher->pitch;
				newitem->roll = launcher->roll;
			}

			newitem->TransRandom = PARACHUTE_PHASE_1;

			UWord			chuteStatus = 0;
			EndFlightStatus	theReport = EFS_Parachute;

			if (launcher->Status.size == AIRSTRUCSIZE)
			{
				bool	safeOverFrance = (AirStrucPtr(launcher)->nationality != NAT_RAF);
									
				if (safeOverFrance != newitem->OverFrance())
					chuteStatus |= PARACHUTE_DEAD;
			}

			UWord	openChance = Math_Lib.rnd();
			if (openChance > 8192)
				chuteStatus |= PARACHUTE_CHUTE_OPEN;
			else
			{
				theReport = EFS_PILOTLOST;

				chuteStatus |= PARACHUTE_DEAD;

				if (openChance > 4096)
					chuteStatus |= PARACHUTE_CHUTE_ESCAPED;
				else
					chuteStatus |= PARACHUTE_CHUTE_FAILED;
			}

			if (	(chuteStatus & PARACHUTE_DEAD)
				&&	(launcher->Status.size == AIRSTRUCSIZE)	)
				AirStrucPtr(launcher)->ai.diaryptr->KillPilot();
			
			if (trackthis && launcher == Manual_Pilot.ControlledAC2)
				Squad_Diary.UpdatePlayerLog(theReport);
			
			newitem->TransRandom |= (chuteStatus << PARACHUTE_SHIFT);
			AddTransientItemToWorld(newitem, worldptr);
		}
	}
	else
	{
		_Miles.PlayOnce(FIL_SFX_YELP1, launcher);
		if (	canopyPtr
			&&	(canopyVal < BS_DEAD)	)
			*canopyPtr = BS_DAMLV2;

		if (launcher == Manual_Pilot.ControlledAC2)
		{
			Squad_Diary.UpdatePlayerLog(EFS_PILOTLOST);

			Manual_Pilot.controlmode=ManualPilot::PILOTDEAD;
#if defined(BOB_LINUX)
			bob_death_via = 2;
#endif
			Manual_Pilot.DeathSequenceOverride((AirStrucPtr)launcher,AUTO_DEATHSEQUENCE);

			View_Object->SetToDeathView(DEATH_SKID);
		}
	}

	Squad_Diary.UpdateACDamage();
}

void	TransObj::LaunchBarage(	mobileitem* launcher,
								SLong		launchtime )
{
	SLong			mintime = launchtime / 2;
	SWord			howlong = 0;
	SWord			thistimer;
	SWord			count;
	SLong			groundheight;
	TransientItem*	newitem;
	UWord			totaltime = mintime + Math_Lib.rnd(mintime);
	UWord			maxhowmany;
	UWord			howmany;
	SWord			ttime;

	if (Three_Dee.IsItVisible(launcher->World)==true)
	{
		maxhowmany = (3 * totaltime)/150;
		howmany = maxhowmany / 2;
		howmany += Math_Lib.rnd(howmany);

		ttime = ((totaltime / howmany)*10) - 167;

		groundheight = GetGroundLevel(launcher);

		for (count = 0; count < howmany; count++)
		{
			thistimer = 167 + Math_Lib.rnd(ttime);
			howlong += thistimer;

			newitem = SimplifiedSpriteLaunch(launcher,ShockwaveShape,howlong/10,MOBILE_BARAGE);
			if (newitem)
			{

				newitem->World.X = launcher->World.X + Math_Lib.rnd(40000) - 20000;
				newitem->World.Z = launcher->World.Z + Math_Lib.rnd(40000) - 20000;
				newitem->World.Y = groundheight;

				AddTransientItemToWorld(newitem, *newitem->currworld);
			}
		}
	}
}

void	TransObj::LaunchDelayedExplosion(mobileitem* launcher,WorldStuff& worldptr)
{
	SLong			delay;
	TransientItem*	newitem;

	delay = 150 + Math_Lib.rnd(150);

	newitem = LaunchGuidedMissile(launcher,(itemptr) launcher,
									InvisibleLauncher,delay,MOBILE_DELEXP);

	if (newitem)
	{
		newitem->TransRandom = 2;

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::LaunchFlak(mobileitem* launcher,ShapeNum theShape, WorldStuff& worldptr)
{
	LaunchTurbulance(launcher,4,worldptr);

	if (WithinVisibleRange(launcher->World,300000))
	{
		SLong	count,howlong,newx,newy,newz;

		UWord	killChance = Math_Lib.rnd(64);

		howlong = 0;
		for (count = 0; count < 8; count++)
		{
			howlong += Math_Lib.rnd(80);

			TransientItem*	newitem = SimplifiedSpriteLaunch(launcher,theShape,howlong,MOBILE_FLAK);
			if (newitem)
			{
				MinAnimData*	mad = (MinAnimData*)newitem->Anim;
				mad->IsInvisible = 1;

				newx = Math_Lib.rnd(60000) - 30000;
				newy = Math_Lib.rnd(60000) - 30000;
				newz = Math_Lib.rnd(60000) - 30000;

				newitem->World.X += newx;				
				newitem->World.Z += newy;				
				newitem->World.Y += newz;				

				if (killChance == count)
					newitem->TransRandom = 1;

				AddTransientItemToWorld(newitem, worldptr);
			}
		}
	}
}

void	TransObj::LaunchRicochet(mobileitem* launcher,WorldStuff& worldptr)
{
	TransientItem*	newitem;
	UWord			count;

	newitem = SimplifiedSpriteLaunch(launcher,DustShape,LIFETIME_MINIEX / 6,MOBILE_STATIONARY);
	if (newitem)
	{
		AddTransientItemToWorld(newitem,worldptr);
		_Miles.PlaySample((FileNum) (FIL_SFX_RICOCHET_SOFT_SURFACE1+Math_Lib.rnd(5)), (ItemBasePtr) newitem);
	}

	if (desiredFPS <= realFPS)
	{
		for (count = 0; count < 3; count++)
		{
			newitem = SimplifiedSpriteLaunch(launcher,SparkShape,
											10,MOBILE_RICOCHET);
			if (newitem)
			{
				SLong	vel = 100 + Math_Lib.rnd(100);

				newitem->hdg = (Angles) Math_Lib.rnd();
				newitem->pitch = (Angles) Math_Lib.rnd(16000);
				newitem->vel_ = vel*1000;

				newitem->CalcVels();

				AddTransientItemToWorld(newitem,worldptr);
			}
		}
	}
}

void	TransObj::LaunchSpark(mobileitem* launcher,WorldStuff& worldptr)
{
	if (	WithinVisibleRange(launcher->World,100000)
		&&	(desiredFPS <= realFPS)		)
	{
		TransientItem*	newitem;
		UWord			count;

		for (count = 0; count < 2; count++)
		{
			newitem = SimplifiedSpriteLaunch(launcher,SparkShape,
											40,MOBILE_GANDF);
			if (newitem)
			{
				SLong	vel = Math_Lib.rnd(100);

				newitem->hdg = (Angles) (launcher->hdg + ANGLES_180Deg - Math_Lib.rnd(ANGLES_120Deg) + ANGLES_60Deg);				
				newitem->pitch = Angles(Math_Lib.rnd(ANGLES_90Deg)-ANGLES_45Deg);
				newitem->vel_ = vel*1000;
				newitem->CalcVels();

				AddTransientItemToWorld(newitem,worldptr);
			}
		}
	}
}

void TransObj::LaunchExplosion(mobileitem* launcher,WorldStuff& worldptr,int	strength)
{
	TransientItem*	newitem;
	SLong			dx, dy, dz, dh;
	SLong			distance;
	SWord			thehdg, thehdg1;
	SWord			pitch;
	SLong			radius;
	SWord			sin_ang,cos_ang;
	ShapeDescPtr	sshp;

	newitem	= RelativeSpriteLaunch(launcher,launcher->shape,HugeExplosionShape,100,MOBILE_BIGEXP);
	if (newitem)
	{

		AddTransientItemToWorld(newitem, worldptr);
	}

	LaunchSkinDebris(launcher,worldptr);
	LaunchSparkDebris(launcher,worldptr);			
}

void TransObj::LaunchSparkDebris(mobileitem* launcher, WorldStuff& worldptr)
{
	if (desiredFPS <= realFPS)
	{
		int				count;
		TransientItem*	newitem;

		for (count = 0; count < 8; count++)
		{
			newitem = LaunchUnguidedMissile(launcher,SparkShape,200,MOBILE_GANDF);
			if (newitem)
			{
				SLong	vel = 100 + Math_Lib.rnd(200);

				newitem->hdg = (Angles) Math_Lib.rnd();
				newitem->pitch = Angles(Math_Lib.rnd(ANGLES_90Deg)-ANGLES_45Deg);
				newitem->vel_ = vel * 1000;
				newitem->CalcVels();

				AddTransientItemToWorld(newitem,worldptr);
			}
		}
	}
}

void TransObj::LaunchSkinDebris(mobileitem* launcher, WorldStuff& worldptr)
{
	if (desiredFPS <= realFPS)
	{
		int				count;
		TransientItem*	newitem;
		SLong			tot = 2 + Math_Lib.rnd(4);

		for (count = 0; count < tot; count++)
		{
			newitem = LaunchUnguidedMissile(	launcher,		
												DebrisMechShape,
												300,MOBILE_DEBRIS);
			if (newitem)
			{
				SLong	vel = 100 + Math_Lib.rnd(200);

				newitem->hdg = (Angles) Math_Lib.rnd();			
				newitem->roll = (Angles) Math_Lib.rnd();	
				newitem->pitch = Angles(Math_Lib.rnd(ANGLES_90Deg)-ANGLES_45Deg);
				newitem->vel_ = vel*1000;
				newitem->CalcVels();
				newitem->TransRandom = 0;

				if ((newitem->shape >= DebrisStartShape) && (newitem->shape <= DebrisEndShape))
				{
					DebrisAnimData*	adptr = (DebrisAnimData*) newitem->Anim;
					adptr->frameno = Math_Lib.rnd(4);
				}

				AddTransientItemToWorld(newitem,worldptr);
			}
		}
	}
}

void TransObj::LaunchDeadACPart(AirStruc* launcher,BitFlags bitflag, WorldStuff &worldptr, Bool	blowup)
{
}

void TransObj::LaunchBitsOffPart(	ItemPtr		launcher,
									ShapeNum	theShape,
									animptr&	adptrold,
									UByteP		damageptr,
									WorldStuff&	worldptr,
									UByte		lastdamage,
									UByteP		lastdamptr,
									UWord		blowup,
									Bool		noFlash	)
{
	TransientItem*	newitem;
 	int				index;
	int				damageoffset;
	animptr			adptr;

	newitem = LaunchUnguidedMissile((mobileitem* )launcher,
									theShape,
									LIFETIME_ACPART,MOBILE_DEADACPART,TRUE);
	if (newitem)
	{
		adptr = newitem->Anim;

		if (launcher->Status.size == TRANSIENTSIZE)
			newitem->Launcher = ((TransientItem*)launcher)->Launcher;

		damageoffset = adptrold.Offset(damageptr);
		SetBitsOff(theShape,adptrold,adptr,damageoffset);

		if (damageptr == lastdamptr)
			adptr[damageoffset] = lastdamage;
		else
			adptr[damageoffset] = BS_DAMLV2;

		adptr.SetItemState(DEAD);

		if (blowup)
		{
			UWord	newhdg = Math_Lib.rnd();
			UWord	newpitch = (Math_Lib.rnd()*ANGLES_60Deg) >> 16;
			Float	sin_ang, cos_ang;
			SLong	vel = 100 + ((Math_Lib.rnd() * blowup)>>14);
			vel *= 1000;
			Float	velhori;
			SLong	vely;

			Math_Lib.high_sin_cos((Angles)newpitch,sin_ang,cos_ang);

			Float	fvel = Float(vel);
			vely = fvel * sin_ang;
			velhori = fvel * cos_ang;

			newitem->hdg = (Angles) newhdg;			
			newitem->vel_y = vely;
			Math_Lib.high_sin_cos(newitem->hdg,sin_ang,cos_ang);
			newitem->vel_x = velhori * sin_ang;
			newitem->vel_z = velhori * cos_ang;
		}

		newitem->TransRandom = Math_Lib.rnd();

		SHAPE.BreakOffTrail(newitem->Launcher,theShape,adptrold);

		SLong				nolaunchers = ((MinAnimData*)adptr)->nolaunchers;
		MoveGunAnimData*	weap;
		if (nolaunchers)
		{
			weap = (MoveGunAnimData*) newitem->Anim;
			for (index=0; index < nolaunchers; index++)
			{
				weap->weaponlaunchers[index].hdg = 0;
				weap->weaponlaunchers[index].pitch = 0;
				weap->weaponlaunchers[index].Stores = 0;
				weap->weaponlaunchers[index].LoadedStores = 0;
				weap->weaponlaunchers[index].stationshape = 0;
			}
		}

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void TransObj::LaunchSmokeTrail(mobileitem* launcher,WorldStuff& worldptr)
{
	TransientItem*	newitem;

	newitem = LaunchGuidedMissile(	launcher,
									(itemptr )launcher,
									SMKTRL,
									LIFETIME_SMOKETRAIL,MOBILE_SMOKETRAIL);
	if (newitem)
	{
		MoveGunAnimData*	adptr = (MoveGunAnimData*)newitem->Anim;
		WeapAnimData*		weapon = (WeapAnimData*) &adptr->weaponlaunchers[0];

		SHAPE.InitTrailFields((UByteP)weapon,0,32000,LT_FUEL);

		LaunchVapourStream((UByteP)weapon,SMKTRL);

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void TransObj::LaunchGroundExplosion(mobileitem* launcher,WorldStuff& worldptr)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(	launcher,
										LargeFireShape,
										LIFETIME_GROUNDEXP,MOBILE_GROUNDEXP);
	if (newitem)
	{
		_Miles.PlaySample((FileNum) (FIL_SFX_EXPLOSION_OILDRUM1+Math_Lib.rnd(5)), (ItemBasePtr) newitem);

		SLong	groundlevel;

		groundlevel = GetGroundLevel(newitem);

			newitem->World.Y=groundlevel;

		newitem->TransRandom = SmokeLaunchDelay;

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void TransObj::LaunchSmoulder(mobileitem* launcher,WorldStuff& worldptr,Bool	uselch)
{
	TransientItem*	newitem;
	newitem = SimplifiedSpriteLaunch(	launcher,
										SmokeStack1Shape,
										4500,
										MOBILE_STATIONARY);

	if (newitem)
	{
		newitem->TransRandom = 0xFFFF;

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::LaunchGuidedExplosion(mobileitem* launcher,WorldStuff& worldptr)
{
}

void	TransObj::LaunchGuidedBurning(mobileitem* launcher,WorldStuff& worldptr)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(	launcher,
										SmallFireShape,
										LIFETIME_SMALLFIRE,
										MOBILE_FIRE);

	if (newitem)
	{
		if ((launcher->Status.size >= MovingSize) && (launcher->Status.size != TransientSize))
		{
			newitem->Target = launcher;
			newitem->pitch = (Angles)50;
		}

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::LaunchGuidedFire(mobileitem* launcher,WorldStuff& worldptr)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(	launcher,
										PLUME1,
										6000,
										MOBILE_STATIONARY);

	if (newitem)
	{
		newitem->TransRandom = 0xFFFF;
		newitem->TimeOfLaunch -= 3000;

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::LaunchBombDrop(mobileitem* launcher,ShapeNum	bombshape,SLong xpos, SLong ypos, SLong zpos,WorldStuff& worldptr,Bool	duff)
{
	TransientItem*	newitem;

	if (duff)
		newitem = LaunchUnguidedMissile((mobileitem* )launcher,bombshape,LIFETIME_BOMB,MOBILE_MUSHROOM);
	else													
		newitem = LaunchUnguidedMissile((mobileitem* )launcher,bombshape,LIFETIME_BOMB,MOBILE_BOMB1STFRAME);

	if (newitem)
	{
		newitem->hdg = Math_Lib.arctan(launcher->vel_x,launcher->vel_z);
		if (launcher == Manual_Pilot.ControlledAC2)
		{
			if (Save_Data.gamedifficulty[GD_GUNCAMERAONTRIGGER] && !_DPlay.Implemented && !_Replay.Record)
			{
				if (Persons2::PlayerSeenAC->classtype->aerobaticfactor != AEROBATIC_LOW)
				{
					_Replay.StartRecordFlag=TRUE;
					_Replay.guncameradelay=BOMBDELAY;
				}
			}
		}

		if (!duff)
			newitem->isArmed = 1;

		newitem->TransRandom = LIFETIME_BOMB - 150;
		newitem->World.X = xpos;
		newitem->World.Y = ypos;
		newitem->World.Z = zpos;

		if (	(launcher->Status.size == AIRSTRUCSIZE)
			&&	(AirStrucPtr(launcher)->classtype->phrasename == PHRASE_HE111)	)
		{
			newitem->TmpLaunchTime = newitem->LaunchTime;
			newitem->pitch = (Angles)(UWord(ANGLES_60Deg) + Math_Lib.rnd(ANGLES_30Deg));
		}
		else
			newitem->TmpLaunchTime = 0;

#ifdef	_BOMBBUG_
		::AfxTrace("VEL:  %d,%d,%d\n",newitem->vel_x,newitem->vel_y,newitem->vel_z);
#endif

		AddTransientItemToWorld(newitem, worldptr);
	}
}

UWord	TransObj::LaunchVapourStream(	UByteP		weapptr,
										ShapeNum	vapshape,
										SWord		velh,
										SWord		vely,
										SWord		resistance,
										UByteP		smkptr	)
{
	UWord			oldindex = 0;
#ifndef	_NOSMOKETRAILS_
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(vapshape);
	WeapAnimData*	weapon = (WeapAnimData*) weapptr;
	SByte			index;

	if (weapon && sdptr->Type.VapourType)
	{
		index = (SByte) weapon->hdg;
		if (index < 0)
		{
			oldindex = -index;
		}

		if (index == 0)
		{
			if (	(weapon->LauncherType == LT_CONTRAIL)
				|| (weapon->LauncherType == LT_MUDDY))
				weapon->pitch = -1;

			weapon->hdg = SHAPE.NextFreeVapour(velh,vely,resistance,smkptr);
		}
	}
#else
	#pragma message (__HERE__ "Smoke-trails disabled!")
#endif
	return(oldindex);
}

void	TransObj::LaunchBigExplosion(mobileitem* launcher,WorldStuff& worldptr,ShapeNum	groundshape)
{
	TransientItem*	newitem;
	SLong			dx, dy, dz, dh;
	SLong			distance;
	SWord			thehdg, thehdg1;
	SWord			pitch;
	SLong			radius;
	SWord			sin_ang,cos_ang;
	ShapeDescPtr	sdptr;
	SWord			shpsize;
	
	_Miles.PlayOnce((FileNum) (FIL_SFX_EXPLOSION_GROUND+Math_Lib.rnd(5)),launcher);

	sdptr = (ShapeDescPtr) SHAPESTUFF.GetShapePtr(groundshape);
	shpsize = sdptr->Size << 4;

	SLong	tot2 = (shpsize * 6)/832;
	SLong	totexp = (tot2 + Math_Lib.rnd(tot2))/2;
	SLong	i;

	for (i=0; i < totexp; i++)
	{
		newitem	= RelativeSpriteLaunch(launcher,groundshape,BEXP,Math_Lib.rnd(100),MOBILE_DELEXP);
		if (newitem)
		{
			MinAnimData*	mad = (MinAnimData*) newitem->Anim;
			mad->IsInvisible = 1;

			thehdg = Math_Lib.rnd();
			radius = Math_Lib.rnd(shpsize);

			Math_Lib.high_sin_cos((Angles)thehdg,sin_ang,cos_ang);		
			dx = (cos_ang * radius) / ANGLES_FRACT;					
			dz = (sin_ang * radius) / ANGLES_FRACT;					

			newitem->World.X += dx;
			newitem->World.Z += dz;
			newitem->World.Y += Math_Lib.rnd(250) - 125;

			AddTransientItemToWorld(newitem, worldptr);
		}
	}

	LaunchSparkDebris(launcher,worldptr);			
}

void	TransObj::LaunchRealShockwave(mobileitem* launcher,UByte strength,WorldStuff& worldptr)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(	launcher,
										ShockwaveShape,
										54,MOBILE_DODAMAGE);
	if (newitem)
	{
		if (launcher->Status.size == TRANSIENTSIZE)
			newitem->Launcher = ((TransientItem*)launcher)->Launcher;

		MissileAnimData*	adptr = (MissileAnimData*) newitem->Anim;
 		adptr->hitstrength = strength;

		newitem->isArmed = 1;

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::LaunchRicochetSmoke(mobileitem* launcher,ShapeNum	theShape,WorldStuff& worldptr)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(	launcher,
										theShape,
										LIFETIME_SMOKE,MOBILE_STATIONARY);
	if (newitem)
	{
		if (launcher->Status.size >= MOBILESIZE)
		{
			newitem->vel_y = launcher->vel_y;
			newitem->vel_x = launcher->vel_x;
			newitem->vel_z = launcher->vel_z;
			newitem->vel_ = launcher->vel_ ;
			newitem->hdg = launcher->hdg;
		}
		SLong	groundlevel;								

		newitem->roll = (Angles) 0;
		newitem->pitch = (Angles) 1;

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::LaunchDustRing(mobileitem* launcher,WorldStuff& worldptr)
{
	TransientItem*	newitem;
	newitem = SimplifiedSpriteLaunch(	launcher,
										DRTSHK,
										300,MOBILE_STATIONARY);

	if (newitem)
		AddTransientItemToWorld(newitem, worldptr);
}

 void	TransObj::LaunchShockwave(mobileitem* launcher,WorldStuff& worldptr)
 {
 	if (desiredFPS <= realFPS)
 	{
 		TransientItem*	newitem;
 
 		newitem = SimplifiedSpriteLaunch(	launcher,
 											ExplosionShockShape,
 											100,MOBILE_STATIONARY);
 		if (newitem)
 		{
 			Three_Dee.pMigLand->GetShadowAngles(newitem->World,newitem->hdg,newitem->pitch,newitem->roll);
 			newitem->World.Y += (METRES01*3);
 
 			AddTransientItemToWorld(newitem, worldptr);
 		}
 	}
 }

void	TransObj::LaunchBirds(mobileitem* launcher,Coords3D&	pos,ShapeNum	birdshape,SLong maxbirds, WorldStuff& worldptr)
{
	if (desiredFPS > realFPS)
		maxbirds = 2;

	TransientItem*	newitem = NULL;
	SLong			halfmax = maxbirds>>1;
	SLong			nobirds = halfmax + Math_Lib.rnd(halfmax);
	SLong			count;

	if (!birdshape)
		birdshape = BirdShape;

	for (count = 0; count < nobirds; count++)
	{
		newitem = SimplifiedSpriteLaunch(	launcher,		
											birdshape,
											LIFETIME_DEBRISLNCHR*4,MOBILE_BIRD);

		if (newitem)
		{
			SLong	vel = (150 + Math_Lib.rnd(50))*1000;

			newitem->World = pos;
			newitem->hdg = (Angles) Math_Lib.rnd();
			newitem->pitch = Angles(Math_Lib.rnd(ANGLES_30Deg));
			newitem->vel_ = vel;
			newitem->CalcVels();

			AddTransientItemToWorld(newitem, worldptr);
		}
	}
}

void	TransObj::LaunchIgniteAmmoBoxes(mobileitem* launcher,UByte gindex,WorldStuff& worldptr)
{
	TransientItem*	newitem;
	UWord			halfdetonate;
	UWord			detonate;
	ShapeNum		shapehit;
	MyGroundVector	pos;
	MinAnimData*	mad = (MinAnimData*) SHAPE.GetGroupItemAnim(launcher,shapehit,gindex,&pos);
	UWord			animoffset = launcher->Anim.Offset(mad);

	halfdetonate = (DEAD - mad->itemstate)*100;
	detonate = halfdetonate + Math_Lib.rnd(halfdetonate);

	newitem = SimplifiedSpriteLaunch(	launcher,
										ShockwaveShape,
										detonate,MOBILE_AMMODEATH);
	if (newitem)
	{
		SLong	groundlevel;								
		groundlevel = GetGroundLevel(newitem);

		newitem->roll = (Angles) CLUSTA;
		newitem->pitch = (Angles) shapehit;
		newitem->TransRandom = animoffset;
		newitem->World.Y = groundlevel;

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::LaunchDustTrail(	mobileitem* launcher,
									WorldStuff& worldptr,
									SByte	distance)
{
}

void	TransObj::LaunchDustTrail2(	mobileitem* launcher,
									WorldStuff& worldptr	)
{
	TransientItem*	newitem;

	newitem = LaunchGuidedMissile(	launcher,
									(itemptr )launcher,
									DUSSHP,
									LIFETIME_SMOKETRAIL,MOBILE_SMOKETRAIL);
	if (newitem)
	{
		MoveGunAnimData*	adptr = (MoveGunAnimData*)newitem->Anim;
		WeapAnimData*		weapon = (WeapAnimData*) &adptr->weaponlaunchers[0];

		SHAPE.InitTrailFields((UByteP)weapon,0,32000,LT_DUST);

		LaunchVapourStream((UByteP)weapon,DUSSHP);

		if (SHAPESTUFF.GetShapePtr(launcher->shape)->AnimDataSize==AIRCRAFTANIM)
		{
			AircraftAnimData*	aptr = (AircraftAnimData*)launcher->Anim;
			aptr->hasdust = TRUE;
		}

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::LaunchMushroomCloud(mobileitem* launcher,SLong impact,WorldStuff& worldptr)
{
	TransientItem*	newitem;
	SLong			count = 0;
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(launcher->shape);
	SLong			sx = sdptr->sx<<4;
	SLong			sz = sdptr->sz<<4;
	SLong			sx2 = sx<<1;
	SLong			sz2 = sz<<1;
	SLong			totsize = sdptr->Size << 4;
	SLong			tot = totsize + ((Math_Lib.rnd()*totsize)>>16);

	sdptr = SHAPESTUFF.GetShapePtr(BDUST);
	if (desiredFPS <= realFPS)
	{
		tot /= (sdptr->Size << 4);
		tot *= impact;
		tot /= 16;
	}
	else
		tot = 1;

	do
	{
		newitem = RelativeSpriteLaunch(		launcher,
											launcher->shape,
											BDUST,
											500,
											MOBILE_STATIONARY);
		if (newitem)
		{

			newitem->World.X += Math_Lib.rnd(sx2) - sx;
			newitem->World.Z += Math_Lib.rnd(sz2) - sz;
			newitem->World.Y += Math_Lib.rnd(500) - 250;

			AddTransientItemToWorld(newitem, worldptr);
		}
		count++;
	}while (count < tot);
}

void	TransObj::LaunchSmokePuff(	mobileitem* launcher,
									ShapeNum	theShape,
									SLong		xpos,
									SLong		ypos,
									SLong		zpos,
									WorldStuff& worldptr)
{
	TransientItem*	newitem;
	newitem = SimplifiedSpriteLaunch(	launcher,
										theShape,
										134,MOBILE_CRATER);
	
	if (newitem)
	{
		UWord	randno = Math_Lib.rnd();
		SWord	heading = ANGLES_180Deg + ((randno>>3) - 4096);
		
		SLong	vel = Math_Lib.rnd()>>12;

		newitem->hdg = (Angles) (launcher->hdg + heading);
		newitem->vel_ = vel*1000;
		newitem->World.X = xpos;
		newitem->World.Y = ypos;
		newitem->World.Z = zpos;
		newitem->TransRandom = 0;

		newitem->pitch = ANGLES_90Deg;
		newitem->CalcVels();

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::LaunchFuelBarrels(mobileitem* launcher,WorldStuff& worldptr)
{
	if (desiredFPS <= realFPS)
	{
		TransientItemPtr	newitem;						
		UByte			count;

		for (count = 0; count < 4; count++)
		{
			newitem = SimplifiedSpriteLaunch((mobileitem*)launcher,CLUSTF,
											LIFETIME_DEBRISLNCHR,MOBILE_DEBRIS);
			if (newitem)
			{
				SLong	vel = 100 + Math_Lib.rnd(150);

				newitem->vel_ = vel*1000;
				newitem->hdg = (Angles)Math_Lib.rnd();
				newitem->pitch = Angles(Math_Lib.rnd(ANGLES_60Deg));
				newitem->CalcVels();
				newitem->World.Y += 100;
				newitem->TransRandom = Math_Lib.rnd();
				AddTransientItemToWorld(newitem,worldptr);
			}
		}
	}
}

void	TransObj::LaunchScatteredFire(mobileitem* launcher,ShapeNum	shapehit,WorldStuff& worldptr)
{
	TransientItem*	newitem;
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(shapehit);
	ShapeDescPtr	sdptr2 = SHAPESTUFF.GetShapePtr(SmallScatFireShape);
	ULong			area_m = (sdptr->sx << 4) * (sdptr->sz << 4);
	ULong			area_s = (sdptr2->sx << 4) * (sdptr2->sz << 4);
	ULong			count = area_m / area_s;
	ULong			i;
	SLong			sx = (sdptr->sx << 4);
	SLong			sz = (sdptr->sz << 4);
	ShapeNum		theshape = SmallScatFireShape;

	if (desiredFPS <= realFPS)
	{
		count /= 16;
		count = count + Math_Lib.rnd(count) + 1;
		if (count > 16)
		{
			theshape = LargeScatFireShape;
			count /= 8;
			if (count > 16)
				count = 16;
		}
	}
	else
		count = 1;

	for (i=0; i < count; i++)
	{
		newitem = SimplifiedSpriteLaunch(launcher,theshape,Math_Lib.rnd(1500)+1500,MOBILE_STATIONARY);
		if (newitem)
		{
			newitem->World.X += ((sx * Math_Lib.rnd())>>15) - sx;
			newitem->World.Z += ((sz * Math_Lib.rnd())>>15) - sz;
			newitem->World.Y = GetGroundLevel(newitem);

			AddTransientItemToWorld(newitem,worldptr);
		}
	}

	LaunchGuidedFire(launcher,worldptr);
}

Bool	TransObj::LaunchVapourTransient(	mobileitem*	launcher,
											SLong			xpos,
											SLong			ypos,
											SLong			zpos,
											int				index,
											int				lifetime,
											WorldStuff&		worldptr,
											ShapeNum		theshape)
{
	Bool	retval = TRUE;
	if (trailcounter >= MaxTrails)
		retval = KillOldestTrail(launcher);

	if (retval)
	{
		TransientItemPtr	newitem;
		newitem = SimplifiedSpriteLaunch(	launcher,
											theshape,
											lifetime,
											MOBILE_STATIONARY);

		if (newitem)
		{
			MoveGunAnimData*	adptr = (MoveGunAnimData*) newitem->Anim;
	
			if (launcher->Status.size == TRANSIENTSIZE)
				newitem->Launcher = NULL;

			newitem->World.X = xpos;
			newitem->World.Y = ypos;
			newitem->World.Z = zpos;

			adptr->weaponlaunchers[0].hdg = -index;
			adptr->weaponlaunchers[0].pitch = -1;
			adptr->weaponlaunchers[0].LauncherType = LT_VAPOUR;
			AddTransientItemToWorld(newitem, worldptr);

			trailcounter++;
		}
		else
			retval = FALSE;
	}

	return(retval);
}

TransientItem* TransObj::LaunchRocket(mobileitem* launcher,ShapeNum	weapshape,SLong xpos, SLong ypos, SLong zpos, WorldStuff& worldptr)
{
	TransientItem* newitem;

	newitem=LaunchUnguidedMissile(launcher,weapshape,LIFETIME_ROCKET,MOBILE_ROCKET);

	if (newitem)
	{
		SLong	vx,vy,vz,vhori;

		if (launcher == Persons2::PlayerSeenAC && !_Replay.Playback && !_Replay.Record)
		{
			((AirStrucPtr)launcher)->fly.pModel->CalcLauncherVel(1500,vx,vy,vz);

			newitem->vel_x = vx;
			newitem->vel_y = vy;
			newitem->vel_z = vz;
			newitem->hdg = Math_Lib.arctan(vx,vz);
		}
		else
		{
			SLong	temp;
			Float	sin_ang,cos_ang;
			SLong	totVel = launcher->vel_ + 1500000;
			Float	totalvel = Float(totVel);


			Math_Lib.high_sin_cos(launcher->pitch,sin_ang,cos_ang);

			newitem->vel_y = totalvel * sin_ang;
			Float	velhori = totalvel * cos_ang;

			Math_Lib.high_sin_cos(launcher->hdg,sin_ang,cos_ang);

			newitem->vel_x = velhori * sin_ang;
			newitem->vel_z = velhori * cos_ang;
			newitem->vel_ = totVel;
		}

		newitem->World.X = xpos;								
		newitem->World.Y = ypos;								
		newitem->World.Z = zpos;

		newitem->TransRandom = 300;

		MoveGunAnimData	*adptr = (MoveGunAnimData*)newitem->Anim;
		WeapAnimData*	weapon = (WeapAnimData*) &adptr->weaponlaunchers[0];

		adptr->itemstate = DEAD;

		SHAPE.InitTrailFields((UByteP)weapon,0,5000,LT_FUEL);

		LaunchVapourStream((UByteP)weapon,newitem->shape);

			newitem->isArmed = 1;

		AddTransientItemToWorld(newitem,worldptr);
	}
	return newitem;					
}

TransientItem* TransObj::LaunchFuelDrop(mobileitem* launcher,ShapeNum	weapshape,WeapAnimData*	weapon,SLong xpos, SLong ypos, SLong zpos, WorldStuff& worldptr)
{
	TransientItem*	newitem;
	newitem=LaunchUnguidedMissile(launcher,weapshape,LIFETIME_BOMB,MOBILE_FUELDROP);

	if (newitem)
	{
		SLong	temp;
		SWord	sin_ang,cos_ang;
		ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(weapshape);

		if (sdptr->Type.VapourType)
		{
			MoveGunAnimData*	adptr = (MoveGunAnimData*)newitem->Anim;

			adptr->weaponlaunchers[0].hdg = weapon->hdg;
			adptr->weaponlaunchers[0].pitch = weapon->pitch;
		}

		weapon->LoadedStores = 0;

		newitem->World.X = xpos;								
		newitem->World.Y = ypos;								
		newitem->World.Z = zpos;

		newitem->TransRandom = 1;

		SWord	tip = Math_Lib.rnd() >> 5;

		newitem->TransRandom += tip;
		newitem->pitch = ANGLES_0Deg;
		if (((AirStrucPtr)launcher)->AcIsPlayer())
		{
			SLong	vx,vy,vz;

			if (!_Replay.Playback && !_Replay.Record)
			{
				((AirStrucPtr)launcher)->fly.pModel->CalcParachuteVel(vx,vy,vz,launcher->hdg,launcher->pitch,launcher->roll,launcher->vel_/10000,-10000, launcher->World.Y);

				newitem->vel_x = vx;
				newitem->vel_y = vy;
				newitem->vel_z = vz;
				newitem->hdg = Math_Lib.arctan(vx,vz);
				newitem->pitch = launcher->pitch;
				newitem->roll = launcher->roll;
			}
			else
			{
				SLong	temp;
				Float	sin_ang,cos_ang;
				SLong	totalvel = launcher->vel_;

				Math_Lib.high_sin_cos(launcher->pitch,sin_ang,cos_ang);
				newitem->vel_y = totalvel * sin_ang;
				SLong velhori = totalvel * cos_ang;
				Math_Lib.high_sin_cos(launcher->hdg,sin_ang,cos_ang);
				newitem->vel_x = velhori * sin_ang;
				newitem->vel_z = velhori * cos_ang;

				newitem->hdg=launcher->hdg;
				newitem->pitch = launcher->pitch;
				newitem->roll = launcher->roll;
			}
		}
		else
			newitem->vel_y -= 200000;

		AddTransientItemToWorld(newitem,worldptr);
	}
	return newitem;		
}

void TransObj::LaunchGunPuff(mobileitem* launcher,SLong xpos, SLong ypos, SLong zpos, WorldStuff& worldptr)
{
	TransientItem*	newitem;
	newitem=LaunchUnguidedMissile(launcher,MigPuffShape,6,MOBILE_GANDF);

	if (newitem)
	{
		newitem->World.X = xpos;								
		newitem->World.Y = ypos;								
		newitem->World.Z = zpos;								

		AddTransientItemToWorld(newitem,worldptr);
	}
}

int bob_gun_now() { return Trans_Obj.View_Object ? int(Trans_Obj.View_Object->TimeOfDay()) : -1; }
SLong TransObj::LaunchWeapon(bool received,
							AirStrucPtr	ac,
							WeapAnimData*	weapon,
							ULong			wpIndex,
							SLong xpos, SLong ypos, SLong zpos,
							WorldStuff& worldptr,
							SLong		muzvel,
							SLong		muzdelay,
							Bool		unarmed)
{
	LnchrType	wptype = (LnchrType) (weapon->LauncherType & LT_MASK);
	ShapeNum	weaponshape = GunfireShape;
	ULong		failchance;
	SWord		amount = 0;
	int			virtualBulletsScale = 1;

	if (weapon->stationshape)
	{
		ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(weapon->stationshape);
		weaponshape = (ShapeNum)sdptr->Type.shapenumber;
	}
	else
		weaponshape = SHAPE.GetWeaponShape(weapon);

	if (unarmed)
	{
		switch (wptype)
		{
			case LT_BOMB:
			case LT_NAPALM:
			case LT_ROCKET:
				amount = 1;
				LaunchBombDrop(ac,weaponshape,xpos,ypos,zpos,worldptr,unarmed);
				break;
			case LT_FUEL:
				amount = 1;
				LaunchFuelDrop(ac,weaponshape,weapon,xpos,ypos,zpos,worldptr);
				break;
		}
	}
	else
	{
		switch (wptype)
		{
			case LT_BOMB:
				amount = 1;
				LaunchBombDrop(ac,weaponshape,xpos,ypos,zpos,worldptr);
				break;
			case LT_NAPALM:
				amount = 1;
				LaunchBombDrop(ac,weaponshape,xpos,ypos,zpos,worldptr);
				break;
			case LT_ROCKET:
				amount = 1;
				LaunchRocket(ac,weaponshape,xpos,ypos,zpos,worldptr);
				break;
			case LT_FUEL:
				amount = 1;
				LaunchFuelDrop(ac,weaponshape,weapon,xpos,ypos,zpos,worldptr);
				break;
			case LT_CANNON:
				virtualBulletsScale = 2;
			case LT_BULLET:
			{
				AircraftAnimData*	acadptr = (AircraftAnimData*) ac->Anim;

				if (!_Replay.Playback && (!(_DPlay.Implemented && ac->uniqueID.commsmove && ac!=Persons2::PlayerSeenAC)))
				{
					if (wptype == LT_CANNON)
						acadptr->cannonshooting = 1;
					else
						acadptr->gunshooting = 1;
				}

				PlayGunSound((mobileitem* )ac,worldptr);
				TransientItem*	currbul;
				if (wptype == LT_CANNON)
				{
					currbul = LaunchOneGunBullet(ac,muzvel,weaponshape,xpos,ypos,zpos,worldptr,weapon->hdg,weapon->pitch);
					LaunchGunPuff(ac,xpos,ypos,zpos,worldptr);
				}
				else
				{
					currbul = LaunchOneGunBullet(ac,muzvel,weaponshape,xpos,ypos,zpos,worldptr,weapon->hdg,weapon->pitch);
				}

				int	noVirtualBullets = bob_gun_rounds(int(ac->classtype->visible), wptype == LT_CANNON, ac->classtype->noGuns / virtualBulletsScale);
				if (bob_gunner_known(int(ac->classtype->visible)) && weapon->LauncherType == LT_BULLET_REAR)
					noVirtualBullets = bob_gunner_rounds(int(ac->classtype->visible));
				if (!received)
				{
					MissileAnimData*	adptr = (MissileAnimData*) currbul->Anim;
					adptr->lastmissile = weapon->currLink;
					adptr->pad = 2;
					adptr->novirtualguns = noVirtualBullets;
					adptr->wpIndex = wpIndex;
					if (adptr->lastmissile)
					{
						TransientItemPtr	tmpitm = PORT_H2P(TransientItemPtr, adptr->lastmissile);
						if (tmpitm->isDeleted)
						{
							adptr->lastmissile = NULL;
							adptr->pad = 3;
						}
						else
							tmpitm->isOwned = 1;
					}
				}
				amount = noVirtualBullets;

				weapon->currLink = PORT_P2H(currbul);
			}
			break;
		}
	}

	if (weapon->LoadedStores)
	{
		weapon->currGun++;

		if (amount > weapon->LoadedStores)
		{
			amount = weapon->LoadedStores;
			weapon->LoadedStores = 0;
		}
		else
			weapon->LoadedStores-=amount;
	}

	if (bob_trace_guns())
		fprintf(stderr, "[gun] t=%d type=%d plr=%d lt=%d muz=%ld dly=%ld nvb=%d amt=%d stores=%d\n", int(View_Object->TimeOfDay()), int(ac->classtype->visible), int(ac==Persons2::PlayerSeenAC), int(wptype), long(muzvel), long(muzdelay), int(ac->classtype->noGuns), int(amount), int(weapon->LoadedStores));
	return amount;
}

void TransObj::LaunchTrailTail( mobileitem*	launcher,
								SLong		xpos,
								SLong		ypos,
								SLong		zpos,
								ShapeNum	globshape,
								WorldStuff&	world)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(	launcher,
										globshape,
										LIFETIME_SMOKE>>1,
										MOBILE_GANDF);
	if (newitem)
	{

		newitem->World.X = xpos;
		newitem->World.Y = ypos;
		newitem->World.Z = zpos;

		AddTransientItemToWorld(newitem,world);
	}
}

void TransObj::LaunchClouds()
{
}

void	TransObj::LaunchCloneGun(	mobileitem* launcher,
									mobileitem* bulletlnchr,
									Nationality nat,
									SWord		noclones,
									SWord		weapindex,
									SWord		weapindex2,
									SWord		bulletdelay,
									SWord		lchtype,
									WorldStuff& worldptr)
{
	if (noclones)
	{
		TransientItemPtr	newitem;
		newitem = LaunchUnguidedMissile(	bulletlnchr,
											CloneShape,
											bulletdelay - Timer_Code.FRAMETIME,
											MOBILE_CLONEGUN );

		if (newitem)
		{
			CloneAnimData*	adptr = (CloneAnimData*) newitem->Anim;

			newitem->nationality = nat;
			newitem->TransRandom = noclones;
			newitem->vel_ = bulletlnchr->vel_;
			newitem->Status.deadtime <<= bulletlnchr->Status.deadtime;

			adptr->weapindex = weapindex2;
			adptr->weapindex2 = weapindex;
			adptr->originitm = PORT_P2H(launcher);
			adptr->delay = bulletdelay;
			adptr->shapename = bulletlnchr->shape;
			adptr->lnchtype = lchtype;

			adptr->IsInvisible = 1;

			newitem->isOwned = 1;

			AddTransientItemToWorld(newitem, worldptr);
		}
	}
	else
		ClearGunFlash(launcher);
}

void	TransObj::LaunchNapalmStrike(mobileitem* launcher,WorldStuff& worldptr)
{
	TransientItem*	newitem;
	int				dx, dz, thedist;
	SWord			hdg = launcher->hdg;
	SWord			sin_ang,cos_ang;
	int				i;
	SLong			wx, wz, noblobs;
	SWord			timedelay = 0;
	Bool			isInRange = FALSE;

	wx = launcher->World.X;
	wz = launcher->World.Z;

	thedist = 750;
	
	Math_Lib.high_sin_cos((Angles)hdg,sin_ang,cos_ang);

	dx = (sin_ang * thedist) >> 15;
	dz = (cos_ang * thedist) >> 15;

	if (WithinVisibleRange(launcher->World,400000))
	{
		newitem = SimplifiedSpriteLaunch((mobileitem*)launcher,EXPLO,20,MOBILE_STATIONARY);
		if (newitem)
		{
			AddTransientItemToWorld(newitem,worldptr);
		}

		isInRange = TRUE;
	}

	noblobs = 1 + (launcher->vel_/160000);
	SWord	thetime;

	ItemPtr	realLauncher;
	if (launcher->Status.size == TRANSIENTSIZE)
		realLauncher = ((TransientItemPtr)launcher)->Launcher;
	else
		realLauncher = launcher;

	if (noblobs > 8)
		noblobs = 8;

	SLong	activecnt = 0;
	if (desiredFPS > realFPS)
		noblobs = 1;

	for (i=0; i < noblobs; i++)
	{
		thetime = 250 - timedelay;
		if (thetime > 0)
		{
			newitem = SimplifiedSpriteLaunch(	launcher,
												EMPTY,
												timedelay,
												MOBILE_NAPALM);
			if (newitem)
			{
				if (!isInRange)
				{
					MinAnimData* mad = (MinAnimData*) newitem->Anim;
					mad->IsInvisible = 1;
				}
				if (i==0)
					newitem->Target = realLauncher;

				activecnt--;
				if (activecnt <= 0)
					activecnt = 2;
				else
					newitem->Status.deadtime = 1;

				newitem->Launcher = realLauncher;
				newitem->pitch = (Angles) thetime;
				newitem->hdg = launcher->hdg;
				newitem->World.X = wx;
				newitem->World.Z = wz;
				newitem->TransRandom = thetime;
				AddTransientItemToWorld(newitem,worldptr);
			}

			wx += dx;
			wz += dz;
			timedelay += 20;
		}
		else
			break;
	}

	LaunchFingersFire(launcher,worldptr);

	if (desiredFPS <= realFPS)
	{
		if (WithinVisibleRange(launcher->World,100000))
		{
			int				count;
			Float			sin, cos;
			Float			velhori;
			SLong			vely;

			for (count = 0; count < 8; count++)
			{
				newitem = SimplifiedSpriteLaunch(launcher,SPARK,250,MOBILE_GANDF);
				if (newitem)
				{
					vely = 150000 + (Math_Lib.rnd(150)*1000);

					newitem->hdg = (Angles) Math_Lib.rnd();
					newitem->vel_y = vely;
					velhori = 300000. - Float(vely);

					Math_Lib.high_sin_cos(newitem->hdg, sin, cos);
					newitem->vel_x = velhori * sin;
					newitem->vel_y = velhori * cos;

					AddTransientItemToWorld(newitem,worldptr);
				}
			}
		}
	}
}

void	TransObj::LaunchCanopyEject(mobileitem* launcher,WorldStuff& worldptr)
{
	if (SHAPESTUFF.GetShapePtr(launcher->shape)->AnimDataSize == AIRCRAFTANIM)
	{
		if (	(launcher != Persons2::PlayerSeenAC)
			&&	(launcher->World.Y < FT_4000)	)
			return;

		AirStrucPtr	ac=	NULL;
		Bool	alreadylaunched = FALSE;
		if (launcher->Status.size == TRANSIENTSIZE)
		{
			MinAnimData*	mad = (MinAnimData*)launcher->Anim;
			if (mad->repair)
				alreadylaunched = TRUE;
		}
		else
		{
			ac=*launcher;
			alreadylaunched = ac->weap.Ejected;
		}
		if (!alreadylaunched)
		{
			AircraftAnimData	*adptr = (AircraftAnimData*)launcher->Anim;

			if (adptr->CANOPY != BS_DEAD)
			{
				SLong				OpenChance = adptr->CANOPY - BS_DAMLV2;

				bool	canopyState=false;
				if (ac)	
					canopyState = ac->fly.pModel->CanopyOpen();

				OpenChance = (OpenChance * Math_Lib.rnd()) >> 16;
				if (	(OpenChance < 32)
					||	canopyState
					||	(ac->classtype->aerobaticfactor == AEROBATIC_LOW)	)
				{
					if (!ac)
					{
						MinAnimData*	mad = (MinAnimData*)launcher->Anim;
						mad->repair=1;
					}
					else
					{
						if (ac->classtype->aerobaticfactor == AEROBATIC_LOW)
							canopyState = true;

						ac->weap.Ejected=TRUE;
					}

					TransientItem*	newitem;

					newitem=LaunchUnguidedMissile(launcher,launcher->shape,75,MOBILE_CANOPY);
					if (newitem)
					{
						SLong				totalpilots;
						MinAnimData*		mad = (MinAnimData*)newitem->Anim;

						mad->itemstate = DEAD;

						SetBitsOff(launcher->shape,launcher->Anim,newitem->Anim,&adptr->CANOPY-&launcher->Anim);

						if (canopyState)
							mad->IsInvisible = 1;

						totalpilots = SHAPE.GetTotalPilots(launcher->shape);
						if (!totalpilots)	totalpilots = 1;

						if (ac)
							ac->ai.diaryptr->AddEjected(ac,totalpilots);

						newitem->TransRandom = totalpilots + (totalpilots<<8);
						if (!ac)
						{
							TransientItem*	thelauncher = (TransientItem*)*launcher;
							thelauncher->LaunchTime += (totalpilots*150)+75;
						}

						AddTransientItemToWorld(newitem, worldptr);

						if (launcher == Manual_Pilot.ControlledAC2)
						{
							if (View_Object)
								View_Object->SetToParachuteView(NULL);
						}
					}
				}
			}
			else
			{
				UWord	noBlokes = 1;

				if (!ac)
				{
					MinAnimData*	mad = (MinAnimData*)launcher->Anim;
					mad->repair=1;
				}
				else
				{
					ac->weap.Ejected=TRUE;
					ac->ai.diaryptr->AddEjected(ac,1);
				}

				EjectParachutist(ac,noBlokes,1,worldptr);
			}
		}
	}
}

void	TransObj::LaunchGroupThug(	item*		launcher,
									ShapeNum	theshape,
									int			prevgroupno,
									int			prevdep,
									int			nextdep,
									Coords3D	posPrev,
									Coords3D	posNext,
									UWord		panimoff,
									UWord		nanimoff,	
									ItemPtr		theShooter	)
{
	TransientItem*	newitem;
	SLong			thetime,t1, t2;
	UByte			disable1, disable2;
	WorldStuff*	worldptr = mobileitem::currworld;
	SLong			tph,tnh;


	prevdep *= 1000;
	prevdep /= 127;		
	
	nextdep *= 1000;
	nextdep /= 127;

	if (prevdep < 0)
	{
		t1 = -prevdep;
		disable1 = 1;
	}
	else
	{
		disable1 = 0;
		t1 = prevdep;
	}

	if (nextdep < 0)
	{
		disable2 = 1;
		t2 = -nextdep;
	}
	else
	{
		t2 = nextdep;
		disable2 = 0;
	}

	tph = t1>>2;
	tnh = t2>>2;
	t1 = ((3*t1)>>2) + Math_Lib.rnd(tph);
	t2 = ((3*t2)>>2) + Math_Lib.rnd(tnh);

	if (t1 > t2)
		thetime = t1;
	else
		thetime = t2;

	newitem = SimplifiedSpriteLaunch(	launcher,	
										theshape,		
										thetime,	
										MOBILE_THUG);
	
	if (newitem)
	{
		ThugAnimData	*adptr = (ThugAnimData*) newitem->Anim;

		if (adptr)
		{
			adptr->prevcount = t1;
			adptr->nextcount = t2;
			adptr->disableprev = disable1;
			adptr->disablenext = disable2;
			adptr->pXPos = posPrev.X;
			adptr->pYPos = posPrev.Y;
			adptr->pZPos = posPrev.Z;
			adptr->nXPos = posNext.X;
			adptr->nYPos = posNext.Y;
			adptr->nZPos = posNext.Z;
			adptr->panimoff = panimoff;
			adptr->nanimoff = nanimoff;
		}

		newitem->Launcher = theShooter;
		newitem->Target = launcher;

		AddTransientItemToWorld(newitem,*worldptr);
	}
}

TransientItemPtr
TransObj::SimplifiedSpriteLaunch(	Item* launcher,
									ShapeNum shape,
									SLong lifetime,
									AutoMoveCodeTypeSelect movecode)
{
	if (!launcher)
		INT3;

	TransientItemPtr newitem = new TransientItem;

	if (newitem)
	{
		transientcounter++;
		newitem->Target = NULL;
		newitem->Launcher = launcher;
		newitem->nexttogo = NULL;
		newitem->nextmobile = NULL;
		newitem->nexttrans = NULL;
		newitem->waypoint = NULL;

		newitem->hdg =
			newitem->pitch =
			newitem->roll	= ANGLES_0Deg;

		newitem->Next = NULL;

		newitem->World = launcher->World;

		newitem->vel_x =
			newitem->vel_y =
			newitem->vel_z =
			newitem->vel_ = 0;

		newitem->shape = shape;

		if (shape<1)
			_Error.EmitSysErr("Sprite launch (%d)",shape);

		newitem->LaunchTime = lifetime;

		newitem->movecode = movecode;
		newitem->TransRandom = 0;
		newitem->TimeOfLaunch = View_Object->TimeOfDay();

		(void )SHAPE.SetAnimData(newitem,0);

		newitem->TransientItem::AddToList();
	}
	return (newitem);
}

TransientItemPtr
TransObj::RelativeSpriteLaunch(	Item* launcher,
								ShapeNum parentshape,
								ShapeNum shape,
								SLong lifetime,
								AutoMoveCodeTypeSelect movecode)
{
	TransientItemPtr newitem = new TransientItem;

	if (newitem)
	{
		transientcounter++;								

		newitem->Launcher = launcher;
		newitem->nexttogo = NULL;
		newitem->nextmobile = NULL;
		newitem->nexttrans = NULL;
		newitem->waypoint = NULL;

		if ((launcher->Status.size >= MovingSize) && (launcher->Status.size != TRANSIENTSIZE))
			newitem->Target = launcher;									
		else
			newitem->Target = NULL;									

		newitem->hdg =
			newitem->pitch =
			newitem->roll	= ANGLES_0Deg;

		newitem->Next = NULL;

		newitem->World = launcher->World;

		newitem->vel_x =
			newitem->vel_y =
			newitem->vel_z =
			newitem->vel_ = 0;

		newitem->shape = shape;

		newitem->LaunchTime = lifetime;

		newitem->movecode = movecode;
		newitem->TransRandom = 0;
		newitem->TimeOfLaunch = View_Object->TimeOfDay();

		(void )SHAPE.SetAnimData(newitem,0);

		newitem->TransientItem::AddToList();
	}
	return (newitem);
}

TransientItemPtr
TransObj::LaunchUnguidedMissile(	mobileitem* launcher,
									ShapeNum shape,
									SLong lifetime,
									AutoMoveCodeTypeSelect	movecode,
									Bool	inheritanimdata	)
{
	TransientItemPtr newitem = new TransientItem;

	if (newitem)
	{
		transientcounter++;
		newitem->Target = NULL;
		newitem->Launcher = launcher;
		newitem->nexttogo = NULL;
		newitem->nextmobile = NULL;
		newitem->nexttrans = NULL;
		newitem->waypoint = NULL;

		if (launcher->Status.size >= RotatedSize)
		{
			newitem->hdg = launcher->hdg;
			newitem->pitch = launcher->pitch;
			newitem->roll = launcher->roll;
		}
		else
		{
			newitem->hdg = ANGLES_0Deg;
			newitem->pitch = ANGLES_0Deg;
			newitem->roll = ANGLES_0Deg;
		}

		newitem->Next = NULL;

		newitem->World = launcher->World;

		if (launcher->Status.size >= MobileSize)
		{
			SLong wx = 0, wy = 0, wz = 0;
			if((launcher == Persons2::PlayerSeenAC) && (Persons2::PlayerSeenAC->classtype->aerobaticfactor != AEROBATIC_LOW))
				MissManCampSky().GetWind(launcher->World.Y, wx, wy, wz);
#if BOB_LINUX
			if ((wx || wy || wz) && getenv("BOB_TRACE_WINDBULLET")) {
				static int n = 0;
				if ((n++ % 50) == 0)
					fprintf(stderr, "[windbullet] player bullet: wind (%d,%d,%d) %s\n", (int)wx, (int)wy, (int)wz,
					        getenv("BOB_NO_BDG_WINDBULLET") ? "ADDED (revert)" : "not added");
			}
			if (!getenv("BOB_NO_BDG_WINDBULLET"))
				wx = wy = wz = 0;
#endif
	
			newitem->vel_x = launcher->vel_x + wx;
			newitem->vel_y = launcher->vel_y + wy;
			newitem->vel_z = launcher->vel_z + wz;
			newitem->vel_ = launcher->vel_;
		}
		else
		{
			newitem->vel_x = 0;
			newitem->vel_y = 0;
			newitem->vel_z = 0;
			newitem->vel_  = 0;
		}

		newitem->shape = shape;

		newitem->LaunchTime = lifetime;

		newitem->movecode = movecode;
		newitem->TransRandom = 0;
		newitem->TimeOfLaunch = View_Object->TimeOfDay();

		if (inheritanimdata == FALSE)
			SHAPE.SetAnimData(newitem,0);
		else
		{
			animptr	srcanim = launcher->Anim;
			newitem->Anim = launcher->Anim;
			newitem->Anim = SHAPE.CopyAnimData(srcanim,shape);
		}

		newitem->TransientItem::AddToList();
	}
	return (newitem);
}
TransientItemPtr
TransObj::LaunchUnguidedMissile(	item* launcher,
									ShapeNum shape,
									SLong lifetime,
									AutoMoveCodeTypeSelect	movecode,
									Coords3D	&xyz,
									ANGLES		hdg,
									ANGLES		pitch,
									SLong		velx,
									SLong		vely,
									SLong		velz,
									SLong		vel,
									Nationality nat
									)
{
	TransientItemPtr newitem = new TransientItem;

	if (newitem)
	{
		transientcounter++;
		newitem->Target = NULL;
		newitem->nationality = nat;
		newitem->Launcher = launcher;
		newitem->nexttogo = NULL;
		newitem->nextmobile = NULL;
		newitem->nexttrans = NULL;
		newitem->waypoint = NULL;

		newitem->hdg = hdg;
		newitem->pitch = pitch;
		newitem->roll = ANGLES_0Deg;

		newitem->Next = NULL;

		newitem->World = xyz;

		newitem->vel_x = velx;
		newitem->vel_y = vely;
		newitem->vel_z = velz;

		newitem->vel_ = vel;

		newitem->shape = shape;

		newitem->LaunchTime = lifetime;

		newitem->movecode = movecode;
		newitem->TransRandom = 0;
		newitem->TimeOfLaunch = View_Object->TimeOfDay();

		(void )SHAPE.SetAnimData(newitem);

		switch (movecode)
		{
		case MOBILE_PUFFTRAVEL:
		{
			MinAnimData*	mad = (MinAnimData*)newitem->Anim;
			mad->IsInvisible = 1;
			break;
		}
		case MOBILE_PAC:
		{
			MinAnimData*	mad = (MinAnimData*)newitem->Anim;
			mad->itemstate = DEAD;
			break;
		}
		}

		newitem->TransientItem::AddToList();

		AddTransientItemToWorld(newitem, *newitem->currworld);
	}
	return (newitem);
}

TransientItemPtr
TransObj::LaunchGuidedMissile(	mobileitem* launcher,
								itemptr		target,
								ShapeNum	shape,
								SLong		lifetime,
								AutoMoveCodeTypeSelect	movecode)
{
	TransientItemPtr newitem = new TransientItem;

	if (newitem)
	{
		transientcounter++;
		newitem->Launcher = launcher;
		newitem->Target = target;

		newitem->nexttogo = NULL;
		newitem->nextmobile = NULL;
		newitem->nexttrans = NULL;
		newitem->waypoint = NULL;

		newitem->hdg = launcher->hdg;
		newitem->pitch = launcher->pitch;
		newitem->roll = launcher->roll;

		newitem->Next = NULL;

		newitem->World = launcher->World;

		newitem->vel_x = launcher->vel_x;
		newitem->vel_y = launcher->vel_y;
		newitem->vel_z = launcher->vel_z;
		newitem->vel_ = launcher->vel_;

		newitem->shape = shape;

		newitem->LaunchTime = lifetime;

		newitem->movecode = movecode;
		newitem->TransRandom = 0;
		newitem->TimeOfLaunch = View_Object->TimeOfDay();

		(void )SHAPE.SetAnimData(newitem,0);

		newitem->TransientItem::AddToList();
	}
	return (newitem);
}

TransientItemPtr
TransObj::LaunchSuperLauncher(	item*		launcher,
								ShapeNum	weapshape,
								SLong		lifetime,
								AutoMoveCodeTypeSelect	movecode,
								Coords3D	&xyz,
								ANGLES		hdg,
								ANGLES		pitch,
								SLong		velx,
								SLong		vely,
								SLong		velz,
								SLong		vel,
								Nationality nat,
								SWord		weapindex,
								SWord		weapindex2,
								SWord		bulletdelay,
								SWord		noclones,
								SWord		lchtype,
								WorldStuff	&worldptr,
								Bool		isArmed	)
{
	TransientItemPtr	newitem = new TransientItem;
	if (newitem)
	{
		transientcounter++;
		newitem->Target = NULL;
		newitem->nationality = nat;
		newitem->Launcher = launcher;
		newitem->nexttogo = NULL;
		newitem->nextmobile = NULL;
		newitem->nexttrans = NULL;
		newitem->waypoint = NULL;

		newitem->hdg = hdg;
		newitem->pitch = pitch;
		newitem->roll = ANGLES_0Deg;

		newitem->Next = NULL;
		newitem->World = xyz;

		newitem->vel_x = velx;
		newitem->vel_y = vely;
		newitem->vel_z = velz;

		newitem->vel_ = vel;

		newitem->shape = weapshape;
		newitem->LaunchTime = lifetime;
		newitem->movecode = movecode;
		newitem->TransRandom = 0;
		newitem->isOwned = 0;
		newitem->TimeOfLaunch = View_Object->TimeOfDay();

		(void )SHAPE.SetAnimData(newitem);

		newitem->TransientItem::AddToList();

		AddTransientItemToWorld(newitem, worldptr);

		bool	isAC = false;
		if (launcher->Status.size == AIRSTRUCSIZE)
		{
			MoveGunAnimData*	ladptr= (MoveGunAnimData*) ((AirStrucPtr)newitem->Launcher)->Anim;
			WeapAnimData*		weapon = &ladptr->weaponlaunchers[weapindex];

			MissileAnimData*	adptr = (MissileAnimData*) newitem->Anim;
			adptr->lastmissile = weapon->currLink;
			adptr->pad = 4;
			if (	(weapon->LauncherType == LT_BULLET_REAR)
				||	((weapon->LauncherType & LT_MASK) == LT_MOVEGUN)	)
				adptr->novirtualguns = bob_gunner_known(int(((AirStrucPtr)newitem->Launcher)->classtype->visible)) ? bob_gunner_rounds(int(((AirStrucPtr)newitem->Launcher)->classtype->visible)) : 0;
			else
				adptr->novirtualguns = bob_gun_rounds(int(((AirStrucPtr)newitem->Launcher)->classtype->visible), (weapon->LauncherType & LT_MASK) == LT_CANNON, ((AirStrucPtr)newitem->Launcher)->classtype->noGuns);

			adptr->wpIndex = weapindex;
			if (adptr->lastmissile)
			{
				TransientItemPtr	tmpitm = PORT_H2P(TransientItemPtr, adptr->lastmissile);
				if (tmpitm->isDeleted)
				{
					adptr->lastmissile = NULL;
					adptr->pad = 5;
				}
				else
					tmpitm->isOwned = 1;
			}

			weapon->currLink = PORT_P2H(newitem);

			isAC = true;
		}

		if (!isArmed)
			newitem->Status.deadtime = 1;
		
		newitem->isArmed = 1;

		if (noclones)
			LaunchCloneGun((mobileitem*)launcher,newitem,nat,noclones-1,weapindex,weapindex2,bulletdelay,lchtype,worldptr);
		else
			ClearGunFlash(launcher);
	}
	return (newitem);
}

void	TransObj::GeneralItemDamage(mobileitem* launcher,
									mobileitem*	missile,
									WorldStuff&	worldptr,
									SByte	groupindex,
									Bool	accollision)
{
}

#if defined(BOB_LINUX)
extern "C" int bob_record_default(void);
#define BOB_GUNCAM_ATSTART() (Save_Data.gamedifficulty[GD_GUNCAMERAATSTART] || bob_record_default())
#else
#define BOB_GUNCAM_ATSTART() (Save_Data.gamedifficulty[GD_GUNCAMERAATSTART])
#endif
#if BOB_LINUX
#include "BALLIST.H"
static int bob_round_of(TransientItemPtr t)
{	if (!t->Launcher || t->Launcher->Status.size != AIRSTRUCSIZE) return -1;
	if (t->shape == CANNON) return BR_MGFF;
	MoveGunAnimData* la = (MoveGunAnimData*) ((AirStrucPtr) t->Launcher)->Anim;
	const int wi = ((MissileAnimData*) t->Anim)->wpIndex;
	if (!la || wi < 0 || wi >= 10) return BR_303;
	const int lt = la->weaponlaunchers[wi].LauncherType;
	if (lt == LT_BULLET_LUF) return BR_MG17;
	if (lt == LT_BULLET_REAR || (lt & LT_MASK) == LT_MOVEGUN) return BR_MG15;
	return BR_303; }
static void bob_bullet_drag(TransientItemPtr t)
{	if (bob_drag_off()) return;
	const int r = bob_round_of(t); if (r < 0) return;
	long vx = t->vel_x, vy = t->vel_y, vz = t->vel_z;
	static const int tr = getenv("BOB_TRACE_BULLETDRAG") ? atoi(getenv("BOB_TRACE_BULLETDRAG")) : 0;
	struct Trk { TransientItemPtr t; ULong tol; double x, y, z, v0, age; int mark, done; };
	static Trk trk[BR_COUNT];
	if (tr == 2)
	{	Trk& k = trk[r];
		const double v = sqrt(double(vx) * vx + double(vy) * vy + double(vz) * vz) * 1e-4;
		if (k.t != t || k.tol != t->TimeOfLaunch)
		{	if (k.done < 3 && !(k.t && k.mark < 3 && k.age < 2.0))
			{	k.t = t; k.tol = t->TimeOfLaunch; k.x = t->World.X; k.y = t->World.Y; k.z = t->World.Z; k.v0 = v; k.age = 0; k.mark = 0;
				fprintf(stderr, "[bdrag] %s launch v=%.0f alt=%.0f\n", bob_round_name(r), v, t->World.Y * 0.01); } }
		else
		{	k.age += Timer_Code.FRAMETIME * 0.01;
			const double dx = (t->World.X - k.x) * 0.01, dy = (t->World.Y - k.y) * 0.01, dz = (t->World.Z - k.z) * 0.01, s = sqrt(dx * dx + dy * dy + dz * dz);
			while (k.mark < 3 && s >= 200.0 * (k.mark + 1))
			{	fprintf(stderr, "[bdrag] %s s=%.0f v=%.0f t=%.3f\n", bob_round_name(r), s, v, k.age);
				if (++k.mark == 3) k.done++; } } }
	bob_drag_apply(r, vx, vy, vz, t->World.Y * 0.01, Timer_Code.FRAMETIME);
	t->vel_x = vx; t->vel_y = vy; t->vel_z = vz; }
#endif
void TransObj::MobileBullet(TransientItemPtr transit,WorldStuff& world)
{

	if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
		transit->LaunchTime=0;
	else
	{
 		if ((transit->LaunchTime & 0x04)==0)
		{
			Coords3D	hitcoords;
			UByte		theArea;
			SLong	groundheight = GetGroundLevel(transit,theArea);

			if (!transit->Status.deadtime)
			{
				if (transit->World.Y<=groundheight)
				{

					hitcoords = transit->World;
					hitcoords.Y = groundheight;

					DoImpactGround(transit,hitcoords,theArea);

					MissileAnimData*	adptr = (MissileAnimData*)transit->Anim;
					adptr->IsInvisible = 1;
					transit->Status.deadtime = 1;

					if (adptr->lastmissile)
					{
						TransientItem*	olditm = PORT_H2P(TransientItem*, adptr->lastmissile);

						olditm->isOwned = 0;
						adptr->lastmissile = 0;
						adptr->pad = 6;
					}
				}
				else
				{
					itemptr	 hititem;
					int	gindex;

					hititem=BoxCol::NineSectorCol(transit,hitcoords,gindex);

					if (hititem)
					{
#if BOB_LINUX
						{	static const int s_tr = getenv("BOB_TRACE_BULLETDRAG") ? 1 : 0;
							if (s_tr && transit->Launcher)
							{	const double bx = transit->vel_x * 1e-4, by = transit->vel_y * 1e-4, bz = transit->vel_z * 1e-4;
								const double dx = (transit->Launcher->World.X - hititem->World.X) * 0.01, dy = (transit->Launcher->World.Y - hititem->World.Y) * 0.01, dz = (transit->Launcher->World.Z - hititem->World.Z) * 0.01;
								fprintf(stderr, "[bdhit] round=%s d=%.0f vb=%.0f target_size=%d\n", bob_round_name(bob_round_of(transit)), sqrt(dx*dx+dy*dy+dz*dz), sqrt(bx*bx+by*by+bz*bz), int(hititem->Status.size)); } }
#endif
						MinAnimData*	mad = (MinAnimData*)transit->Anim;
						mad->IsInvisible = 1;
						transit->Status.deadtime = 1;
					}
				}
			}
		}

		if (transit->LaunchTime>0)	
		{
#if BOB_LINUX
			static int dragOn = -1;
			if (dragOn < 0) { extern int rowan_bdg_int(const char*, int); dragOn = rowan_bdg_int("Bullet_DragGravity", 0); }
			if (dragOn && bob_drag_off())
			{
				static const double S[10] = { 2520000, 2690000, 2900000, 3150000, 3480000, 3960000, 4600000, 5380000, 6240000, 7150000 };
				static const double C[10] = { 70, 81, 90, 110, 147, 174, 183, 173, 157, 141 };
				const double vx = transit->vel_x, vy = transit->vel_y, vz = transit->vel_z;
				const double v = sqrt(vx*vx + vy*vy + vz*vz);
				double c = 0;
				if (v > 8100000.0) c = 141;
				else for (int i = 9; i >= 0; i--) if (v > S[i]) { c = C[i]; break; }
				if (c > 0)
				{
					const double dv = c * double(Timer_Code.FRAMETIME) * 0.125e-11 * v * v;
					const double sc = (dv < v) ? (v - dv) / v : 0.0;
					transit->vel_x = SLong(vx * sc);
					transit->vel_y = SLong(vy * sc);
					transit->vel_z = SLong(vz * sc);
					if (getenv("BOB_TRACE_BULLETDRAG")) { static int n = 0; if ((n++ % 400) == 0)
						fprintf(stderr, "[bulletdrag] %.0f m/s: coefficient %.0f, -%.2f m/s this frame (%d cs) = %.0f m/s^2\n",
						        v / 10000.0, c, dv / 10000.0, (int)Timer_Code.FRAMETIME,
						        dv / 10000.0 / (double(Timer_Code.FRAMETIME) / 100.0)); }
				}
			}
			bob_bullet_drag(transit);
#endif
			GAndFriction(transit,0);
		}
	}

	if (transit->LaunchTime<=0)
	{
		MissileAnimData*	adptr = (MissileAnimData*) transit->Anim;
		if (adptr->lastmissile)
		{
			TransientItem*	olditm = PORT_H2P(TransientItem*, adptr->lastmissile);

			olditm->isOwned = 0;
			adptr->lastmissile = 0;
			adptr->pad = 7;
		}

		if (transit->Launcher)
			ClearWeaponChain((mobileitem*)transit->Launcher,PORT_P2H(transit),adptr->wpIndex);
		else
			INT3;

		AddTransientItemToDeadList(transit);
	}
}
void TransObj::MobilePuffTravel(TransientItemPtr transit,WorldStuff& world)
{
	int timeleft=transit->LaunchTime;

	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		GAndFriction(transit,0);
	}
	else
	{
		SLong	groundheight = GetGroundLevel(transit);
		if (transit->World.Y > groundheight)
		{
			SeenFlak(transit);

			LaunchFlak(transit,transit->shape,world);
			AddTransientItemToDeadList(transit);
		}
	}
}

void	TransObj::MobileBombDrop(TransientItemPtr transit,WorldStuff& world)
{
	int timeleft=transit->LaunchTime;

	if (timeleft>0)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		if (transit->TransRandom > timeleft)
		{
			_Miles.PlaySample(FIL_SFX_BOMB_WHISTLE, (ItemBasePtr) transit);
			transit->TransRandom = 0;
		}

		if ((transit->LaunchTime & 0x04)==0)
		{
			bool	isArmed;
			if ((LIFETIME_BOMB-timeleft)>125)
				isArmed = true;
			else
				isArmed = false;

			Coords3D hitcoords;
			SLong	groundheight;
			UByte	theArea;
			groundheight = GetGroundLevel(transit,theArea);

			if (transit->World.Y<=groundheight)
			{
				hitcoords = transit->World;
				hitcoords.Y = groundheight + METRES01;

				if (isArmed)
					DoImpactGround(transit,hitcoords,theArea);
				else
					LaunchDustRing(transit,world);

				transit->World.Y = hitcoords.Y;
				_Miles.StopSample(FIL_SFX_BOMB_WHISTLE,(ItemBasePtr) transit);

				transit->LaunchTime = 0;

			}
		}

		if (transit->LaunchTime>0)	
		{
			GAndFriction(transit,50);

			AddWindDrift(transit);
			transit->BombPitch();
		}
	}
	else
	{
		AddTransientItemToDeadList(transit);
	}
}

void	TransObj::MobileFuelDrop(TransientItemPtr transit,WorldStuff& world)
{
	int timeleft=transit->LaunchTime;
	if (timeleft>0)
	{
		SWord	randmask = transit->TransRandom;
		SWord	nosound = randmask & 1;

		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		randmask >>= 1;

		Angles	angdelta = (Angles)randmask;

		transit->pitch += angdelta;

		GAndFrictionFixedPitch(transit,0);

		if ((transit->LaunchTime & 0x04)==0)
		{
			UByte	theArea;
			SLong	groundheight = GetGroundLevel(transit,theArea);

			if (transit->World.Y <= groundheight)
			{

				Coords3D	hitpos = transit->World;
				hitpos.Y = groundheight + METRES01;
				DoImpactGround(transit,hitpos,theArea);
				_Miles.StopSample(FIL_SFX_BOMB_WHISTLE,transit);
				transit->LaunchTime = 0;
			}
			else
			{
				if (	(nosound == 1)
					&&	(transit->vel_y < -50000)		)
				{
					_Miles.PlaySample(FIL_SFX_BOMB_WHISTLE,transit);
					transit->TransRandom = 0 + (randmask << 1);
				}
			}
		}
	}
	else
		AddTransientItemToDeadList(transit);
}

void TransObj::MobileDeadACPart(TransientItemPtr transit,WorldStuff& worldptr)
{
	int timeleft=transit->LaunchTime;

	if (timeleft>0)
	{
		SWord	frametime;

		frametime = Timer_Code.FRAMETIME;

		if ((transit->LaunchTime-=frametime)<0)
			transit->LaunchTime=0;

		UWord	ltrnd;
		SByte	tmp;
		ANGLES	angdelta;

		ltrnd = transit->TransRandom;

		tmp = (ltrnd & 0x03)<<6;

		ltrnd >>=2;

		angdelta = (Angles)(tmp*frametime);

		transit->roll += angdelta;

		tmp = (ltrnd & 0x03)<<6;

		ltrnd >>=2;

		angdelta = (Angles)(tmp*frametime);

		transit->hdg += angdelta;

		tmp = (ltrnd & 0x03)<<6;

		ltrnd >>=2;

		angdelta = (Angles)(tmp*frametime);

		transit->pitch += angdelta;

		GAndFriction(transit,OrdinaryDrag,OrdinaryDrag);

		if ((transit->LaunchTime & 0x04)==0)
		{
			UByte	theArea;
			SLong	groundheight = GetGroundLevel(transit,theArea);
			if (transit->World.Y <= groundheight)
			{
				Coords3D	hitpos = transit->World;
				hitpos.Y = groundheight;

				DoImpactGround(transit,hitpos,theArea);
				transit->LaunchTime = 0;
			}
			else
			{
				if (BoxCol::NineSectorColPiloted(transit))
					transit->LaunchTime=0;
			}
		}
	}
	else
	{
		AddTransientItemToDeadList(transit);
	}
}

void TransObj::MobileSmokeTrail(TransientItemPtr transit,WorldStuff& world)
{
	if (transit->Target->Status.size == AirStrucSize)
	{
		ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(transit->Target->shape);
		if (sdptr->AnimDataSize == AIRCRAFTANIM)
		{
			AircraftAnimData	*adptr = (AircraftAnimData*) ((ItemPtr)transit->Target)->Anim;

			if (adptr->hasdust == TRUE)
			{
				transit->World = transit->Target->World;
				transit->uniqueID.changed = TRUE;
			}
			else
				AddTransientItemToDeadList(transit);
		}
		else
			AddTransientItemToDeadList(transit);
	}
	else
		AddTransientItemToDeadList(transit);

}

void TransObj::MobileGAndF(TransientItemPtr transit,WorldStuff& world)
{
	SLong	timeleft = transit->LaunchTime;

	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		GAndFriction(transit,100);
		if (transit->TransRandom == 1)
			transit->pitch = ANGLES_0Deg;

		if ((transit->LaunchTime & 0x04)==0)
		{
			SLong	groundheight = GetGroundLevel(transit);
			if (transit->World.Y <= groundheight)
				AddTransientItemToDeadList(transit);
		}
	}
	else
		AddTransientItemToDeadList(transit);
}

void TransObj::MobileGroundExp(TransientItemPtr transit,WorldStuff& world)
{
	SLong	timeleft = transit->LaunchTime;

	if (timeleft)
	{
		_Miles.PlayLooped(FIL_SFX_SMALL_FIRE_LOOP, (ItemBasePtr) transit);

		SWord	frametime;

		frametime = Timer_Code.FRAMETIME;

		if ((transit->LaunchTime-=frametime)<0)
			transit->LaunchTime=0;

	}
	else
	{
		AddTransientItemToDeadList(transit);
	}
}

void TransObj::MobileMovingSmoke(TransientItemPtr transit,WorldStuff& world)
{
	SLong	timeleft = transit->LaunchTime;

	if (timeleft)
	{
		SWord	frametime = Timer_Code.FRAMETIME;
		SLong	testvel;
		UWord	deadshape = UWord(transit->pitch);

		if ((transit->LaunchTime-=frametime)<0)
			transit->LaunchTime=0;

		if ((transit->LaunchTime & 6)==0)
		{

			UWord	thistime = UWord(transit->roll);
			if (thistime)
			{
				UWord	timepassed = thistime - timeleft;
				if (timepassed > transit->TransRandom)
				{
					if (deadshape)
					{
						TransientItem*	newitem;
						newitem = LaunchUnguidedMissile(transit,
														(ShapeNum)deadshape,
														800,
														MOBILE_MOVSMK);

						if (newitem)
						{
							newitem->roll = (Angles) 0;
							newitem->pitch = (Angles) 0;
							AddTransientItemToWorld(newitem, world);
						}
					}

					transit->LaunchTime = 0;
				}
			}
			else
			{
				if (transit->vel_y / 1000 > (frametime<<2))
					transit->vel_y -= ((frametime*1000)>>1);
			}
		}

		if (deadshape == 0)
		{
			Float	dfrac = Float(frametime) * 0.000244140625;
			Float	dvel = Float(transit->vel_);
			Float	dvelx = Float(transit->vel_x);
			Float	dvelz = Float(transit->vel_z);

			dvel *= dfrac;
			dvelx *= dfrac;
			dvelz *= dfrac;
			
			transit->vel_ -= dvel;
			transit->vel_x -= dvelx;
			transit->vel_z -= dvelz;

		}
		else
		{
		}

		transit->World.Y += (transit->vel_y * frametime)/10000;

		transit->World.X += (transit->vel_x * frametime) / 10000;
		transit->World.Z += (transit->vel_z * frametime) / 10000;

		transit->uniqueID.changed = TRUE;

		AddWindDrift(transit);
	}
	else
		AddTransientItemToDeadList(transit);
}

void TransObj::MobileExplosion(TransientItemPtr transit,WorldStuff& world)
{
	SLong	timeleft = transit->LaunchTime;
	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		if ((timeleft & 0x04)==0)
		{
			_Miles.PlayLooped(FIL_SFX_NAPALM_SIZZLE,transit);
			if (!transit->Status.deadtime)
			{
				itemptr		hititem;
				Coords3D	hitcoords;
				int			gindex;

				hititem=BoxCol::NineSectorCol(transit,hitcoords,gindex);
				if (hititem)
					LaunchSmallThug(transit,hititem,NapalmThugShape,gindex,timeleft*2);
			}
		}

		UWord	smkdelay = transit->TransRandom >> 8;
		UWord	tottime = transit->TransRandom & 0xFF;
		SWord	smoketime = smkdelay;
		smoketime -= Timer_Code.FRAMETIME;
		if ((smoketime < 0) && tottime)
		{
			SLong	tdist = tottime - timeleft;
			if (transit->Status.Drawn)
			{
				ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(transit->shape);
				SLong	width,length;
				SLong	area;
				SLong	i,nosmoke;
				SLong	maxx, maxz,minx,minz;
				SWord	sin_ang,cos_ang;
				SLong	xoff,zoff,xoff2,zoff2;
				SLong	currlength,currwidth,rlength,rwidth;
				SLong	clength,cwidth;
				ShapeNum	theShape;
				SLong		theMovement;

					theShape = FireballShape;
					theMovement = MOBILE_MOVSMK;

				width = sdptr->sx<<5;
				length = sdptr->sz<<5;

				length = (tdist*length) / tottime;
				width = (tdist*width) / tottime;

				clength = length >> 1;
				cwidth = width >> 1;

				TransientItemPtr	newitem;
				newitem = SimplifiedSpriteLaunch(	transit,
													theShape,
													550,
													(AutoMoveCodeTypeSelect)theMovement);

				if (newitem)
				{
					newitem->vel_y = 50000;
					newitem->World.X += Math_Lib.rnd(width) - cwidth;
					newitem->World.Z += Math_Lib.rnd(length) - clength;
					newitem->World.Y = GetGroundLevel(newitem) + 250;
					newitem->roll = (Angles) 0;
					newitem->pitch = (Angles) 0;
					AddTransientItemToWorld(newitem, world);
				}
			}

			transit->TransRandom = 0;
			smoketime = 40 - ((40 * tdist) / tottime);
		}

		transit->TransRandom = UWord(smoketime);
		transit->TransRandom <<= 8;
		transit->TransRandom |= tottime;
	}
	else
	{
		TransientItem*	newitem;
		if (WithinVisibleRange(transit->World,300000))
		{
			SWord			lifetime = transit->pitch;
			SLong			scatterno,size1;
			ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(transit->shape);
			ShapeDescPtr	sdptr2 = SHAPESTUFF.GetShapePtr(SmallFireShape);
			SLong			size2 = (sdptr2->sx<<4) * (sdptr2->sz<<4);
			SLong			wx,wz;
			SLong			sizex,sizez;
			SLong			sizex2,sizez2;
			SLong			i;

			size1 = (sdptr->sx<<4) * (sdptr->sz<<4);
			scatterno = size1 / size2;
			scatterno = (lifetime * scatterno)/240;

			sizex = sdptr->sx<<4;
			sizez = sdptr->sz<<4;

			sizex2 = (lifetime * sizex) / 240;
			sizez2 = (lifetime * sizez) / 240;

			sizex = sizex2 >> 1;
			sizez = sizez2 >> 1;

			scatterno = (scatterno>>1) + Math_Lib.rnd(scatterno>>1);

			for (i = 0; i < 3; i++)
			{
				newitem = SimplifiedSpriteLaunch(	transit,
													LargeScatFireShape,
													1500,
													MOBILE_STATIONARY);
				if (newitem)
				{
					wx = (sizex*Math_Lib.rnd()) - sizex2;
					wz = (sizez*Math_Lib.rnd()) - sizez2;

					newitem->World.X += wx;
					newitem->World.Z += wz;
					newitem->World.Y = GetGroundLevel(newitem);

					AddTransientItemToWorld(newitem, world);
				}
			}
		}

		if (!transit->Status.deadtime && transit->Target)
		{
			newitem = SimplifiedSpriteLaunch(	transit,
												SCORCH,
												6000,
												MOBILE_STATIONARY);
			if (newitem)
			{
				newitem->hdg = transit->hdg;
				newitem->pitch = transit->pitch;
				newitem->roll = transit->roll;

				AddTransientItemToWorld(newitem, world);
			}
		}

		AddTransientItemToDeadList(transit);
	}
}

void TransObj::MobileTimerExplosion(TransientItemPtr transit,WorldStuff& worldptr)
{
	SLong	timeleft = transit->LaunchTime;

	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;
	}
	else
	{
		LaunchMiniExplosion(transit,worldptr);

		AddTransientItemToDeadList(transit);
	}
}

void TransObj::MobileFlare(TransientItemPtr transit,WorldStuff& worldptr)
{
	int timeleft=transit->LaunchTime;
	if (timeleft>0)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		if ((transit->LaunchTime & 0x04)==0)
		{
			Coords3D hitcoords;
			SLong	groundheight;
			UByte	theArea;

			groundheight = GetGroundLevel(transit,theArea);

			if (transit->World.Y<=groundheight)
			{
				transit->World.Y = groundheight;
				transit->LaunchTime = 0;

				SLandLight lightDef;
				lightDef.pos=transit->World;
				lightDef.color.r=0xFF00;
				lightDef.color.g=0xFF00;
				lightDef.color.b=0xFF00;
				lightDef.timer=50;
				lightDef.range=25000;

				LaunchSmallFlash(transit,worldptr);
				LaunchSmoulder(transit,worldptr);
			}
		}

		if (transit->LaunchTime>0)	
			GAndFriction(transit,0);
	}
	else
		AddTransientItemToDeadList(transit);
}

void	TransObj::MobileGroundDebris(TransientItemPtr transit, WorldStuff& worldptr)
{
	SLong	timeleft = transit->LaunchTime;

	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		if (transit->shape == PLUME2)
		{
			SLong	oldvy = transit->vel_y;

			GAndFriction(transit,OrdinaryDrag);

			if ((transit->vel_y <= 0) && (oldvy > 0))
			{
				transit->vel_x /= 2;
				transit->vel_z /= 2;
			}
		}
		else
			GAndFriction(transit,OrdinaryDrag);

		if ((timeleft & 0x04)==0)
		{
			SLong	groundheight = GetGroundLevel(transit);

			if (transit->World.Y < groundheight)
			{
				transit->World.Y = groundheight;
				if (transit->shape == NapalmFingerShape)
					LaunchGuidedBurning(transit,worldptr);
				else
				{
					if (transit->shape != BoxShape)
						_Miles.PlaySample(FileNum(FIL_SFX_DEBRIS_SHOWER1+Math_Lib.rnd(4)), (ItemBasePtr) transit);
					else
						_Miles.PlaySample(FileNum(FIL_SFX_DEBRIS_THUD1+Math_Lib.rnd(4)), (ItemBasePtr) transit);
				}

				AddTransientItemToDeadList(transit);
			}
			else
			{
				UWord	transpants = SWord(transit->TransRandom);
				if (transpants)
				{
					SByte	pitchover = transpants & 0xFF;
					SByte	rollover = (transpants & 0xFF00)>>8;

					transit->roll += (Angles)(rollover<<4);
					transit->pitch += (Angles)(pitchover<<4);
				}
				else
				{
					float	vx = transit->vel_x;
					float	vz = transit->vel_z;
					SLong	vh;
					
					fastMath.FloatToInt(&vh,fastMath.FastSqrt(vx*vx+vz*vz));

					transit->pitch = Math_Lib.arctan(transit->vel_y, vh);
				}
			}
		}
	}
	else
	{
		AddTransientItemToDeadList(transit);
	}
}

void	TransObj::MobileFire(TransientItemPtr transit, WorldStuff& world)
{
	SLong	timeleft = transit->LaunchTime;

	if (timeleft)
	{
		_Miles.PlayLooped(FIL_SFX_SMALL_FIRE_LOOP, (ItemBasePtr) transit,96);

		SWord	frametime;
		frametime = Timer_Code.FRAMETIME;		

		if ((transit->LaunchTime-=frametime)<0)
			transit->LaunchTime=0;

		SWord launchtime = (SWord )transit->TransRandom;
		launchtime-=frametime;

		if (transit->Target)
		{
			transit->World.X = transit->Target->World.X + SWord(transit->hdg);
			transit->World.Y = transit->Target->World.Y + SWord(transit->pitch);
			transit->World.Z = transit->Target->World.Z + SWord(transit->roll);
			transit->uniqueID.changed = TRUE;
		}

	}
	else
	{
		AddTransientItemToDeadList(transit);
	}
}

void	TransObj::MobileTroop(TransientItemPtr transit, WorldStuff&)
{
	SLong	timeleft = transit->LaunchTime;
	if (timeleft)
	{
		if (transit->Target)
		{
			MinAnimData*	mad = (MinAnimData*)((ItemPtr)transit->Target)->Anim;
			mad->IsInvisible = 1;

			transit->Target = NULL;
		}

		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		MoveBlokeWithBrain(transit,transit->TransRandom);
	}
	else
		AddTransientItemToDeadList(transit);
}

void TransObj::MobileParachute(TransientItemPtr transit, WorldStuff&	world)
{
	SLong			timeleft = transit->LaunchTime;
	SLong			timedist;
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(transit->shape);
	UWord			chutePhase = transit->TransRandom & PARACHUTE_PHASE_MASK;
	UWord			chuteStatus = transit->TransRandom >> PARACHUTE_SHIFT;

	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		if (sdptr->AnimDataSize != TROOPANIM)
		{
			TransientItemPtr	transitmaster = (TransientItemPtr) transit->Target;
			if (transitmaster)
			{
				transit->hdg = transitmaster->hdg;
				
				UWord	randno = transitmaster->TransRandom & PARACHUTE_PHASE_MASK;
				if (randno == PARACHUTE_PHASE_5)
				{
					if (chutePhase == PARACHUTE_PHASE_2)
					{
						SHAPE.ResetAnimData_NewShape(transit,CHUTE2);
						transit->TransRandom = (transit->TransRandom & PARACHUTE_MASK) + PARACHUTE_PHASE_4;
						transit->LaunchTime = 300;
						transit->World = transitmaster->World;
						transit->uniqueID.changed = TRUE;
						transit->Target = NULL;
						transit->vel_ = transit->vel_x = transit->vel_y = transit->vel_z = 0;

						transitmaster->Target = NULL;
					}
				}
			}
			else
			{
				if (chutePhase == PARACHUTE_PHASE_3)
				{
					GAndFriction(transit,5000);
					_Miles.PlayLooped(FIL_SFX_PARACHUTE_LOOP,transit,96);
				}
			}
		}
		else
		{
			UByte	theArea;
			SLong	groundheight = GetGroundLevel(transit,theArea);

			if (chutePhase != PARACHUTE_PHASE_5)
			{

				if (chutePhase > PARACHUTE_PHASE_3)
				{
					SWord	thepitch = transit->pitch;
					SWord	theroll = transit->roll;
					SWord	reqPitch = -ANGLES_90Deg;
					SWord	reqRoll = ANGLES_0Deg;
					UWord	doneCount = 0;
					SLong	delta;
					ULong	deltaSquare;


					GAndFriction(transit,OrdinaryDrag);

					delta = thepitch - reqPitch;
					deltaSquare = ULong(delta * delta);

					if (deltaSquare < (256*256))
					{
						thepitch = reqPitch;
						doneCount++;
					}
					else
					{
						if (thepitch > reqPitch)
							transit->pitch -= Angles(256);
						else
							transit->pitch += Angles(256);
					}

					delta = theroll - reqRoll;
					deltaSquare = ULong(delta * delta);

					if (deltaSquare < (256*256))
					{
						theroll = reqRoll;
						doneCount++;
					}
					else
					{
						if (theroll > reqRoll)
							transit->roll -= Angles(256);
						else
							transit->roll += Angles(256);
					}

					if ((transit->vel_y < -200000) && (doneCount==2))
					{
						if (((AirStrucPtr)transit->Launcher)->AcIsPlayer())
							View_Object->Quit3D(2000);

						if ((transit->World.Y - groundheight) > FT_200)
						{
							Anim_Control.SetPlayerAnim(transit,ANIMATION_PULL_CHUTE);

							transit->roll = ANGLES_0Deg;
							transit->TransRandom = (transit->TransRandom & PARACHUTE_MASK) + PARACHUTE_PHASE_3;
						}
						else
						{
							if (	(transit->Launcher->Status.size == AIRSTRUCSIZE)
								&&	((chuteStatus & PARACHUTE_DEAD)==0)	)
								AirStrucPtr(transit->Launcher)->ai.diaryptr->KillPilot();

							_Miles.PlayOnce(FIL_SFX_VOX_FAILED_CHUTE,transit);

							Anim_Control.SetPlayerAnim(transit,ANIMATION_AARGH);

							transit->Target = NULL;
							transit->TransRandom = (transit->TransRandom & PARACHUTE_MASK) + PARACHUTE_PHASE_2;
						}
					}
					else
					{
						if ((transit->World.Y - groundheight) < FT_200)
						{
							if (((AirStrucPtr)transit->Launcher)->AcIsPlayer())
								View_Object->Quit3D(2000);
							if (	(transit->Launcher->Status.size == AIRSTRUCSIZE)
								&&	((chuteStatus & PARACHUTE_DEAD)==0)	)
								AirStrucPtr(transit->Launcher)->ai.diaryptr->KillPilot();

							_Miles.PlayOnce(FIL_SFX_VOX_FAILED_CHUTE,transit);

							Anim_Control.SetPlayerAnim(transit,ANIMATION_AARGH);

							transit->Target = NULL;
							transit->TransRandom = (transit->TransRandom & PARACHUTE_MASK) + PARACHUTE_PHASE_2;
						}
					}
				}
				else
				{
					if (chutePhase==PARACHUTE_PHASE_2)
					{
						if (transit->Target)
						{
							GAndFriction(transit,2000);

							SWord	pitchDelta = SWord(transit->pitch) / 10;

							transit->pitch -= Angles(pitchDelta);

							_Miles.PlayLooped(FIL_SFX_PARACHUTE_LOOP,transit,96);
						}
						else
						{
							GAndFriction(transit,OrdinaryDrag);

							transit->pitch += ANGLES_5Deg;
							transit->roll += ANGLES_1Deg;
						}
					}
					else
					{
						GAndFriction(transit,OrdinaryDrag);
						if (Anim_Control.Finished(transit,ANIMATION_PULL_CHUTE))
						{
							TroopAnimData*	adptr = (TroopAnimData*)transit->Anim;
							TransientItem*	newitem;

							if (chuteStatus & PARACHUTE_CHUTE_OPEN)
							{
								_Miles.PlayOnce(FIL_SFX_PARACHUTE_OPEN,transit,64);

								newitem = LaunchGuidedMissile(	transit,
																transit,
																PCHUT1,
																transit->LaunchTime,
																MOBILE_PARACHUTE	);
								if (newitem)
								{
									MinAnimData*	mad = (MinAnimData*)newitem->Anim;
									mad->IsInvisible = 1;

									transit->Target = newitem;
									transit->isOwned = 1;
									adptr->goodchute = 1;
									adptr->haschute = 1;

									newitem->TransRandom = PARACHUTE_PHASE_2;
									newitem->pitch = ANGLES_0Deg;
									newitem->roll = ANGLES_0Deg;
									newitem->isOwned = 1;

									AddTransientItemToWorld(newitem, world);
								}
							}
							else
							{
								if (chuteStatus & PARACHUTE_CHUTE_ESCAPED)
								{
									_Miles.PlayOnce(FIL_SFX_VOX_FAILED_CHUTE,transit);

									newitem = LaunchUnguidedMissile(transit,
																	PCHUT1,
																	1000,
																	MOBILE_PARACHUTE);
									if (newitem)
									{
										newitem->TransRandom = PARACHUTE_PHASE_3;
										newitem->pitch = ANGLES_0Deg;
										newitem->roll = ANGLES_0Deg;

										AddTransientItemToWorld(newitem, world);
									}
								}
								else
								{
									_Miles.PlayOnce(FIL_SFX_VOX_FAILED_CHUTE,transit);
								}
							}

							transit->TransRandom = (transit->TransRandom & PARACHUTE_MASK) + PARACHUTE_PHASE_2;
							if (transit->Target)
								Anim_Control.SetPlayerAnim(transit,ANIMATION_GOOD_CHUTE);
							else
								Anim_Control.SetPlayerAnim(transit,ANIMATION_AARGH);
						}
					}
				}

				AddWindDrift(transit);						

				if (transit->World.Y <= groundheight)
				{
					UWord	randpoo = Math_Lib.rnd();

					transit->World.Y = groundheight;

					if (transit->Target)
					{
						_Miles.StopSample(FIL_SFX_PARACHUTE_LOOP,transit);

						Anim_Control.SetPlayerAnim(transit,ANIMATION_LAND_GOOD);
						_Miles.PlayOnce(FileNum(FIL_SFX_PARACHUTE_OOF1 + (randpoo>>15)),transit);
					}
					else
					{
						_Miles.StopSample(FIL_SFX_VOX_FAILED_CHUTE,transit);

						Anim_Control.SetPlayerAnim(transit,ANIMATION_LAND_SPLAT);
						_Miles.PlayOnce(FIL_SFX_YELP5,transit);

						if (randpoo > 8192)
				 			Three_Dee.pMigLand->GetShadowAngles(transit->World,transit->hdg,transit->pitch,transit->roll);
					}

					SLong	aliveTime = 500;
					if ( IsWater( theArea ) )
					{
						if (transit->Target && WithinVisibleRange(transit->World,1000000))
						{
							LaunchDingyChap(transit,world);
							aliveTime = 0;
						}

						_Miles.PlayOnce(FIL_SFX_RICOCHET_WATER1,transit);
						LaunchSplashSmall((mobileitem*)transit,world);
					} else {
						_Miles.PlayOnce(FIL_SFX_PARACHUTE_LAND_GROUND,transit);
						LaunchDustRing(transit,world);
					}

					transit->LaunchTime = aliveTime;
					transit->vel_ = transit->vel_x = transit->vel_y = transit->vel_z = 0;
	
					transit->TransRandom = (transit->TransRandom & PARACHUTE_MASK) + PARACHUTE_PHASE_5;
				}
			}
			else
			{
				if ( IsWater( theArea ) )
					transit->World.Y -= Timer_Code.FRAMETIME;
			}
		}
	}
	else
	{
		bool		killnow = true;
		if (sdptr->AnimDataSize == TROOPANIM)
		{
			if (transit->Target)
			{
				TransientItem*	targ = (TransientItem*) *transit->Target;
				targ->Target = NULL;
				targ->LaunchTime = 0;
				targ->isOwned = 0;

				transit->Target = NULL;
			}

			AirStrucPtr	theLauncher = (AirStrucPtr)*transit->Launcher;
			if (theLauncher->AcIsPlayer())
			{
				killnow = false;
				View_Object->Quit3D(0);
			}
			else
				transit->isOwned = 0;
		}
		else
		{
			if (transit->Target)
			{
				TransientItem*	targ = (TransientItem*) *transit->Target;
			
				killnow = false;

				targ->Target = NULL;
				targ->LaunchTime = 0;

				transit->Target = NULL;
			}

			transit->isOwned = 0;
		}

		if (killnow)
			AddTransientItemToDeadList(transit);
	}
}

void TransObj::MobileBarage(TransientItemPtr transit, WorldStuff&	world)
{
	SLong	timeleft = transit->LaunchTime;
	SWord	frametime = Timer_Code.FRAMETIME;

	if (timeleft)													
	{
		if ((transit->LaunchTime-=frametime)<0)
			transit->LaunchTime=0;
	}
	else
	{
		SLong	groundheight = GetGroundLevel(transit) + METRES01;

		transit->World.Y = groundheight;

		_Miles.PlaySample((FileNum) (FIL_SFX_EXPLOSION_TANK+Math_Lib.rnd(3)), (ItemBasePtr) transit);
		if (transit->Status.Drawn == 1)
		{
			if (Math_Lib.rnd() > 32768)
				LaunchSmallFlash((mobileitem*)transit,world);
			else
			{
				LaunchFlash((mobileitem*)transit,0,world);
				LaunchDirtMedium((mobileitem*)transit,world);
			}
		}

		AddTransientItemToDeadList(transit);
	}
}

void TransObj::MobileDelayedExplosion(TransientItemPtr transit, WorldStuff& worldptr)
{
	SLong	timeleft = transit->LaunchTime;
	SWord	frametime;

	frametime = Timer_Code.FRAMETIME;

	if (timeleft && transit->Target)
	{
		transit->World.X = transit->Target->World.X;
		transit->World.Y = transit->Target->World.Y;
		transit->World.Z = transit->Target->World.Z;
		transit->uniqueID.changed = TRUE;

		if ((transit->LaunchTime-=frametime)<0)
			transit->LaunchTime=0;

		if (!CheckCommsValid(transit->Target))
		{
			transit->TransRandom = 1;
			transit->LaunchTime = 0;
	
			AddTransientItemToDeadList(transit);
		}
	}
	else
	{
		switch (transit->TransRandom)
		{
			case 1:
				AddTransientItemToDeadList(transit);
				break;
			case 2:
			{
				TransientItem*	newitem = SimplifiedSpriteLaunch(	transit->Launcher,
																	ExplosionThugShape,
																	0,
																	MOBILE_DELEXP	);
				if (newitem)
				{
					newitem->Target = transit->Target;
					newitem->World = transit->Target->World;
					newitem->TransRandom = 3;

					AddTransientItemToWorld(newitem,worldptr);
				}

				AddTransientItemToDeadList(transit);
				break;
			}
			case 3:
			{
				BoxCol::SpecificCollision(transit,transit->Target);
				AddTransientItemToDeadList(transit);
			}
			break;
			case 4:
			{
				AirStrucPtr	ac = (AirStrucPtr)*transit->Target;
				if (!_Replay.Playback)
				{
					Squad_Diary.SetKilledAC(ac,ac->Anim);

					ac->vel_x = ac->vel_y = ac->vel_z = ac->vel_ = 0;
					ExplodeAC(ac,ac,worldptr);

					Squad_Diary.UpdateKilledAC();
				}
				else
				{
					LaunchBigExplosion(ac,worldptr,ac->shape);
					LaunchFingers(ac,worldptr);
				}

				if (ac == Persons2::PlayerSeenAC)
					_Miles.StopEngine();

				LaunchAircraftFire(ac,ac->World,worldptr);

				AddTransientItemToDeadList(transit);
			}
			break;
			default:
			{
				if (WithinVisibleRange(transit->World,300000))
				{
					MinAnimData*	mad = (MinAnimData*) transit->Anim;
					mad->IsInvisible = 0;

					_Miles.PlaySample((FileNum) (FIL_SFX_EXPLOSION_GROUND+Math_Lib.rnd(5)), (ItemBasePtr) transit);

					transit->LaunchTime = 100;
					transit->TransRandom = 1;

					LaunchSkinDebris(transit,worldptr);
				}
			}
			break;
		}
	}
}

void TransObj::MobileFlak(TransientItemPtr transit, WorldStuff& worldptr)
{
	SLong	timeleft = transit->LaunchTime;
	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		AddWindDrift(transit);
	}
	else
	{
		TransientItem*	newitem;
		UWord	randno = Math_Lib.rnd();

		if (randno > 16384)
			LaunchSmallFlash(transit,worldptr);

		newitem = SimplifiedSpriteLaunch(transit,transit->shape,400,MOBILE_STATIONARY);
		if (newitem)
		{
			_Miles.PlaySample((FileNum)(FIL_SFX_FLAK1+((3*randno)>>16)),newitem);

			AddTransientItemToWorld(newitem,worldptr);
		}

		if (transit->TransRandom)
		{
			float	distx, disty, distz;
			const float	flakSizeSquared = 1000.f*1000.f;

			ItemPtr	trg = transit->currworld->getfirstitem(transit->currworld->GetSector(transit));
			while (trg)
			{
				if (trg->Status.size == AIRSTRUCSIZE)
				{
					distx = transit->World.X - trg->World.X;
					disty = transit->World.Y - trg->World.Y;
					distz = transit->World.Z - trg->World.Z;

					if ((distx*distx+disty*disty+distz*distz) < flakSizeSquared)
					{
						int	rightWing = NULL;

						ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(trg->shape);
						if (sdptr->AnimDataSize == AIRCRAFTANIM)
						{
							AircraftAnimData*	adptr = (AircraftAnimData*)trg->Anim;
							
							rightWing = &adptr->RIGHTWINGIN - UByteP(adptr);
						}
						else
						{
							if (sdptr->AnimDataSize == SIMPLEAIRCRAFTANIM)
							{
								SimpleAircraftAnimData*	adptr = (SimpleAircraftAnimData*)trg->Anim;

								rightWing = &adptr->RIGHTWINGIN - UByteP(adptr);
							}
						}

						if (rightWing)
							SHAPE.ForceWeaponDamage(trg,transit->Launcher,trg->shape,trg->Anim,-1,rightWing,DMT_BULLET,200);

						break;
					}
				}

				trg=trg->Next;
			}
		}

		AddTransientItemToDeadList(transit);
	}
}

void TransObj::MobileSparkTrail(TransientItemPtr transit, WorldStuff& worldptr)
{
	SLong	timeleft = transit->LaunchTime;
	if (timeleft)
	{
		SWord	frametime = Timer_Code.FRAMETIME;
		if ((transit->LaunchTime-=frametime)<0)
			transit->LaunchTime=0;

		if (transit->TmpLaunchTime && (transit->TmpLaunchTime != 65535))
		{
			timeleft = transit->TmpLaunchTime;
			timeleft -= frametime;
			if (timeleft < 0)
				timeleft = 0;
			transit->TmpLaunchTime = timeleft;
		}

		if (!CheckCommsValid(transit->Target))
		{
			transit->LaunchTime = transit->TmpLaunchTime = 0;

			AddTransientItemToDeadList(transit);
		}
	}
	else
	{
		if (transit->Target)
		{
			MinAnimData*	mad;
			mobileitem*		parent = (mobileitem*) transit->Target;

			mad = (MinAnimData*)parent->Anim;

			if (	(parent->movecode == MOBILE_NOPPILOT)
				||	(parent->movecode == AUTO_RESURRECT)
				||	mad->IsInvisible
				||	(transit->TmpLaunchTime==0)				)
				AddTransientItemToDeadList(transit);
			else
			{
				if (WithinVisibleRange(parent->World,100000))
				{
					UWord	theShape = transit->TransRandom & 0x7FFF;

					SLong	maxlife = Math_Lib.rnd(100) * (MPH100 - (parent->vel_/1000));
					maxlife /= MPH100;
					maxlife += ((MPH100-(parent->vel_/1000))*50)/MPH100;
					if (maxlife < 0)
						maxlife = Math_Lib.rnd(30);

					transit->LaunchTime = maxlife;

					maxlife = transit->pitch;
					maxlife>>=1;
					maxlife += Math_Lib.rnd(maxlife);

					TransientItemPtr	newitem;
					newitem = SimplifiedSpriteLaunch(	parent,
														(ShapeNum)theShape,
														maxlife,
														MOBILE_GANDF);

					if (newitem)
					{
						if ((transit->TransRandom & 0x8000)==0)
						{
							if (transit->hdg)
							{
								SLong	vel = 100 + Math_Lib.rnd(100);

								newitem->pitch = Angles(Math_Lib.rnd(ANGLES_15Deg));
								newitem->vel_ = vel;
								newitem->hdg = (Angles)(Math_Lib.rnd(ANGLES_180Deg) - parent->hdg);

								newitem->CalcVels();
							}
							else
							{
								newitem->vel_ = (100 + Math_Lib.rnd(100))*1000;
								newitem->hdg = (Angles)(Math_Lib.rnd(ANGLES_90Deg) - parent->hdg - ANGLES_45Deg);
								newitem->movecode = MOBILE_STATIONARY;

								newitem->CalcVels();
							}
						}
						else
						{
							newitem->movecode = MOBILE_STATIONARY;
							newitem->World.Y += 200;
						}

						AddTransientItemToWorld(newitem,worldptr);
					}
				}
			}
		}
		else
			AddTransientItemToDeadList(transit);
	}
}

void TransObj::MobileRicochetSmoke(TransientItemPtr transit, WorldStuff& worldptr)
{
#ifdef	_SOUND_TEST_
	SLong	timeleft = transit->LaunchTime;

	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		UWord	rotate = UWord(transit->roll);
		SLong	radius = 5000;
		SWord	sin_ang, cos_ang;
		SLong	xoff,zoff;

		Math_Lib.high_sin_cos((Angles)rotate,sin_ang,cos_ang);

		xoff = (radius * sin_ang)>>ANGLES_SHIFT;
		zoff = (radius * cos_ang)>>ANGLES_SHIFT;

		transit->World = View_Point->World;
		transit->World.X += xoff;
		transit->World.Z += zoff;

		rotate += 256;
		transit->roll = (Angles)rotate;

		_Miles.PlayLooped(FIL_SFX_BARGE_LOOP,transit);
	}
	else
		AddTransientItemToDeadList(transit);
#else
	SLong	timeleft = transit->LaunchTime;

	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		if (transit->vel_)
			GAndFriction(transit,0);
		else
		{
			if (transit->TransRandom == 0xFFFF)
			{
				Coords3D	pos = transit->World;
				pos.Y += 8000 + Math_Lib.rnd(1000);

				Land_Scape.AddSmokeCloud(pos);
			}
		}
	}
	else
	{
		AddTransientItemToDeadList(transit);
	}
#endif
}
void TransObj::MobileEngineStart(TransientItemPtr transit, WorldStuff& worldptr)
{
	AircraftAnimData*	adptr = (AircraftAnimData*)transit->Launcher->Anim;

	SLong	timeleft = transit->LaunchTime;
	if (timeleft)
	{
		SLong		index, xoffset;
		Coords3D	pos;
		mobileitem*	theLauncher = (mobileitem*)*(transit->Launcher);
		SWord		anglextra;

		adptr->enginestart = 1;
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		transit->TransRandom += Timer_Code.FRAMETIME;
		if (transit->TransRandom > 30)
		{
			index = 0;
			while (SHAPE.GetLauncherPoint(theLauncher,index,LT_ENGINE,pos,xoffset))
			{
				TransientItem*	newitem;
				newitem = SimplifiedSpriteLaunch(	theLauncher,
													SMKENG,
													50,
													MOBILE_GANDF	);
				if (newitem)
				{
					anglextra = Math_Lib.rnd(ANGLES_30Deg);
					if (xoffset > 0)
						anglextra = -anglextra;

					newitem->vel_ = 1000;
					newitem->pitch = Angles(newitem->pitch + Math_Lib.rnd(ANGLES_10Deg));
					newitem->hdg = Angles(anglextra-SWord(theLauncher->hdg));
					newitem->World = pos;

					newitem->CalcVels();

					AddTransientItemToWorld(newitem,worldptr);
				}
			}
		}
	}
	else
	{
		adptr->enginestart=0;
		AddTransientItemToDeadList(transit);
	}
}

void TransObj::MobileGuidedBurning(TransientItemPtr transit, WorldStuff& worldptr)
{
	SLong		timeleft = transit->LaunchTime;
	ItemPtr		thetarget = transit->Target;
	
	if (timeleft)
	{
		_Miles.PlayLooped(FIL_SFX_SMALL_FIRE_LOOP, (ItemBasePtr) transit);
		SWord	frametime;

		frametime = Timer_Code.FRAMETIME;

		if ((transit->LaunchTime-=frametime)<0)
			transit->LaunchTime=0;

		transit->World.X = thetarget->World.X - 50;
		transit->World.Y = thetarget->World.Y + 30;
		transit->World.Z = thetarget->World.Z + 70;
		transit->uniqueID.changed = TRUE;

		SLong	groundheight;

		groundheight = GetGroundLevel(transit);

		if (transit->World.Y<groundheight)
			transit->World.Y = groundheight;
	}
	else
		AddTransientItemToDeadList(transit);
}

void TransObj::MobileGuidedFire(TransientItemPtr transit, WorldStuff& worldptr)
{
	SLong	timeleft = transit->LaunchTime;

	if (timeleft && transit->Target)
	{
		_Miles.PlayLooped((FileNum) FIL_SFX_FIREBURN_LOOP, (ItemBasePtr) transit);

		SWord	frametime;

		frametime = Timer_Code.FRAMETIME;

		if ((transit->LaunchTime-=frametime)<0)
			transit->LaunchTime=0;

		transit->World.X = transit->Target->World.X;
		transit->World.Y = transit->Target->World.Y;
		transit->World.Z = transit->Target->World.Z;
		transit->uniqueID.changed = TRUE;

		SLong	groundheight;

		groundheight = GetGroundLevel(transit);

		if (transit->World.Y<groundheight)
			transit->World.Y = groundheight;
	}
	else
		AddTransientItemToDeadList(transit);
}

void TransObj::MobileATeam(TransientItemPtr transit, WorldStuff& worldptr)
{
	ItemPtr	theLauncher = transit->Launcher;
	UWord	animoff = transit->TransRandom;
	SLong	timeleft = transit->LaunchTime;
	if (timeleft)
	{
		SWord	frametime = Timer_Code.FRAMETIME;

		if ((transit->LaunchTime-=frametime)<0)
			transit->LaunchTime=0;

		if ((animoff & 0x8000)==0)
		{
			SWord	oldhdg = transit->hdg;

			transit->hdg = (Angles) (transit->vel_x / 1000);

			GAndFrictionFixedPitch(transit,OrdinaryDrag);

			transit->hdg = (Angles) oldhdg;

			SWord	hdgmag,pitchmag;

			hdgmag = (transit->vel_z / 1000) >> 8;
			pitchmag = transit->vel_z & 0xFF;

			transit->roll += (Angles) hdgmag;
			transit->pitch += (Angles) pitchmag;

			if ((transit->LaunchTime & 0x04)==0)
			{
				UByte	theArea;
				SLong	groundheight = GetGroundLevel(transit,theArea);
				if (transit->World.Y <= groundheight)
				{

					Coords3D	hitcoords;

					transit->World.Y = groundheight;
					transit->TransRandom |= 0x8000;

					hitcoords = transit->World;

					DoImpactGround(transit,hitcoords,theArea);

					ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(theLauncher->shape);
					if (SHAPESTUFF.GetShapeScale(sdptr) != SHP_GRP)
					{
						UWord	oldSector = worldptr.GetSector(*theLauncher);

						theLauncher->World = transit->World;

						if (oldSector != worldptr.GetSector(*theLauncher))
						{
							worldptr.RemoveFromSector(theLauncher,oldSector);
							worldptr.AddToWorld(theLauncher);
						}

						if (theLauncher->Status.size >= RotatedSize)
						{
							rotitem*	tmpitm = (rotitem*) theLauncher;

							tmpitm->hdg = transit->hdg;
							tmpitm->pitch = transit->pitch;
							tmpitm->roll = transit->roll;
						}

						transit->LaunchTime = 0;
					}
				}
			}
		}

	}
	else
	{
		MinAnimData*	mad;
		animptr			adptr = theLauncher->Anim;

		adptr += (animoff & 0x7FFF);

		mad = (MinAnimData*) adptr;
		mad->IsInvisible = 0;

		if ((mad->itemstate != DEAD) && (theLauncher->Status.size >= MovingSize))
		{
			ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(theLauncher->shape);

			theLauncher->Status.deadtime = sdptr->DeadTime;
			theLauncher->Status.deadscale = sdptr->DeadScale;
			theLauncher->Status.deaded = TRUE;

			LaunchDelayedExplosion((mobileitem*)theLauncher,worldptr);
		}

		AddTransientItemToDeadList(transit);
	}
}

void	TransObj::MobileDustRing(TransientItemPtr transit, WorldStuff& world)
{
}

void	TransObj::MobileBird(TransientItemPtr transit, WorldStuff& world)
{
	SLong			timeleft=transit->LaunchTime;
	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		if ((transit->LaunchTime & 0x04)==0)
		{
			SLong	groundheight = GetGroundLevel(transit);

			if (transit->World.Y < groundheight)
			{
				transit->World.Y = groundheight + 50;
				transit->vel_y = 50000 + (Math_Lib.rnd(100)*1000);
			}

			if (transit->vel_y < -50000)
				transit->vel_y = 50000 + (Math_Lib.rnd(100)*1000);
		}

		if (Math_Lib.rnd() > 62000)
			_Miles.PlayOnce(FIL_SFX_AMB_BIRD_TWEET1,transit);

		GAndFriction(transit,OrdinaryDrag);
	}
	else
		AddTransientItemToDeadList(transit);
}

void	TransObj::MobileAmmoBoxes(TransientItemPtr transit, WorldStuff& world)
{
	TransientItemPtr	newitem;						
	SLong			timeleft=transit->LaunchTime;
	UByte			count;

	if (timeleft)
	{
		SWord	frametime;
		SLong	groundheight;
		UWord	triggerspark;

		frametime = Timer_Code.FRAMETIME;						

		if ((transit->LaunchTime-=frametime)<0)
			transit->LaunchTime=0;

		if (desiredFPS <= realFPS)
		{
			newitem = SimplifiedSpriteLaunch((mobileitem*)transit,SparkShape,300,MOBILE_DEBRIS);
			if (newitem)
			{
				SLong	vel = 100 + Math_Lib.rnd(100);

				newitem->hdg = (Angles) Math_Lib.rnd();			
				newitem->pitch = Angles(Math_Lib.rnd(ANGLES_45Deg));
				newitem->vel_ = vel*1000;
				newitem->TransRandom = 0;					
				newitem->CalcVels();

				AddTransientItemToWorld(newitem,world);

				_Miles.PlaySample((FileNum) (FIL_SFX_RICOCHET_HARD_SURFACE4+Math_Lib.rnd(4)), (ItemBasePtr) newitem);
			}
		}
	}
	else
	{
		animptr			duffptr = transit->Launcher->Anim;
		duffptr += transit->TransRandom;

		ShapeNum		shapehit = (ShapeNum) UWord(transit->pitch);
		ShapeNum		shapethrow = (ShapeNum) UWord(transit->roll);
		MinAnimData*	adptr = (MinAnimData* ) duffptr;
		SLong			noboxes = 2 + Math_Lib.rnd(4);

		adptr->itemstate = DEAD;

		LaunchBigExplosion((mobileitem*)transit,world,shapehit);
		_Miles.PlaySample((FileNum) (FIL_SFX_EXPLOSION_AIR1+Math_Lib.rnd(3)), (ItemBasePtr) transit);

		if (desiredFPS > realFPS)
			noboxes = 1;

		SLong	vel;
		for (count = 0; count < noboxes; count++)
		{
			newitem = SimplifiedSpriteLaunch(	transit,
												shapethrow,
												LIFETIME_DEBRISLNCHR,
												MOBILE_DEBRIS);
			if (newitem)
			{
				vel = 100 + Math_Lib.rnd(100);

				newitem->hdg = (Angles) Math_Lib.rnd();
				newitem->roll = (Angles) Math_Lib.rnd();
				newitem->pitch = Angles(Math_Lib.rnd(ANGLES_45Deg));
				newitem->vel_ = vel*1000;
				newitem->CalcVels();
				newitem->TransRandom = Math_Lib.rnd();
				AddTransientItemToWorld(newitem,world);
			}
		}

		AddTransientItemToDeadList(transit);
	}
}

void	TransObj::MobileBigExplosion(TransientItemPtr transit, WorldStuff& world)
{
	SLong	timeleft = transit->LaunchTime;
	ItemPtr	pTarget = transit->Target;

	if (timeleft)
	{

		SWord	frametime = Timer_Code.FRAMETIME;

		if ((transit->LaunchTime-=frametime)<=0)
			transit->LaunchTime=0;

		if (pTarget)
		{
			transit->World.Y = pTarget->World.Y;
			transit->World.X = pTarget->World.X;
			transit->World.Z = pTarget->World.Z;
			transit->uniqueID.changed = TRUE;

		}
	}
	else
	{

		AddTransientItemToDeadList(transit);
	}
}

void	TransObj::MobileDummyBomb(TransientItemPtr transit, WorldStuff& world)
{
	SLong	timeleft = transit->LaunchTime;
	if (timeleft)
	{
		SWord	frametime = Timer_Code.FRAMETIME;

		if ((transit->LaunchTime-=frametime)<0)
			transit->LaunchTime=0;

		if (transit->TransRandom > timeleft)
		{
			_Miles.PlaySample(FIL_SFX_BOMB_WHISTLE,transit);
			transit->TransRandom = 0;
		}

		if ((transit->LaunchTime & 0x04)==0)
		{

			SLong	groundheight = GetGroundLevel(transit);
			if (transit->World.Y<groundheight)
			{
				transit->World.Y = groundheight;
				transit->LaunchTime = 0;
				_Miles.PlaySample((FileNum) (FIL_SFX_EXPLOSION_TANK+Math_Lib.rnd(3)), (ItemBasePtr) transit);
			}
		}

		if (transit->LaunchTime>0)	
		{
			GAndFriction(transit,50);

			AddWindDrift(transit);
			transit->BombPitch();
		}
	}
	else
		AddTransientItemToDeadList(transit);
}

void	TransObj::MobileVapourTransient(TransientItemPtr	transit, WorldStuff&	world)
{
}

void	TransObj::MobileRocket(TransientItemPtr	transit, WorldStuff&	world)
{

	SLong	timeleft = transit->LaunchTime;
	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime = 0;

		if ((transit->LaunchTime & 0x04)==0)
		{
			itemptr		hititem;
			Coords3D	hitcoords;
			int			gindex;

			if (transit->Status.deadtime == 0)					
			{
				hititem=BoxCol::NineSectorCol(transit,hitcoords,gindex);
				if (hititem)
				{
					transit->LaunchTime=0;								
				}
				else
				{
					UByte	theArea;
					SLong	groundheight = GetGroundLevel(transit,theArea);
					if (transit->World.Y<=groundheight)
					{

						transit->LaunchTime=0;								

						hitcoords = transit->World;
						hitcoords.Y = groundheight+METRES01;
																			
						DoImpactGround(transit,hitcoords,theArea);
					}
				}
			}
		}

		SWord	burntime = SWord(transit->TransRandom);
		if (!burntime)
			GAndFriction(transit,0);
		else
		{
			ApplyVelocities(transit);

			burntime -= Timer_Code.FRAMETIME;
			if (burntime <= 0)
			{
				burntime = 0;
				SHAPE.DetatchAllVapourStreams(transit,400);
			}
			transit->TransRandom = UWord(burntime);
		}
	}
	else
		AddTransientItemToDeadList(transit);
}

void	TransObj::MobileCloneGun(TransientItemPtr transit, WorldStuff& world)
{
	SLong	timeleft = transit->LaunchTime;

	if (timeleft)
	{

		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;
	}
	else
	{
		CloneAnimData*		adptr = (CloneAnimData*) transit->Anim;
		mobileitem			*theShooter = PORT_H2P(mobileitem*, adptr->originitm);

		if (theShooter->movecode != AUTO_SPAREAC)
		{
			SLong	clonesleft = transit->TransRandom;
			if (clonesleft)
			{
				Coords3D			weappos;
				SLong				index = adptr->weapindex;
				SLong				index2 = adptr->weapindex2;
				WeapAnimData*		weapanim;
				ULong				mvel;
				UWord				mdelay,mburst;
				SLong				velx,vely,velz;
				Float				vel,velh;
				ANGLES				hdg,pitch;
				AutoMoveCodeTypeSelect	mcode;
				SLong				theLifetime;
				ShapeNum			theShape = (ShapeNum) adptr->shapename;
				SWord				muzPitch = 0;
				LnchrType			launchmask = (LnchrType)(adptr->lnchtype & LT_MASK);
				
				vel = transit->vel_;

				switch (launchmask)
				{
					case LT_BOMB:
						theLifetime = LIFETIME_BOMB;
						mcode = MOBILE_BOMBDROP;
						break;
					case LT_ROCKET:
						theLifetime = LIFETIME_ROCKET;
						mcode = MOBILE_ROCKET;
						break;

					default:
						theLifetime = LIFETIME_BULLET;
						mcode = MOBILE_BULLET;
						break;
				}

				weapanim = SHAPE.GetWeaponLauncher((itemptr)theShooter,index,weappos.X,weappos.Y,weappos.Z,mvel,mdelay,mburst,launchmask);
				if (bob_trace_guns() && theShooter->Status.size == AIRSTRUCSIZE)
					fprintf(stderr, "[gunc0] t=%d lt=%d idx=%d wa=%d stores=%d left=%d\n", bob_gun_now(), int(launchmask), int(index), int(weapanim != 0), weapanim ? int(weapanim->LoadedStores) : -1, int(clonesleft));
				if (weapanim && (weapanim->LoadedStores > 0)
					&& !(theShooter->Status.size == AIRSTRUCSIZE && (weapanim->LauncherType & LT_MASK) == LT_MOVEGUN && bob_gunner_known(int(AirStrucPtr(theShooter)->classtype->visible))
						&& bob_gunner_blocked((AirStruc*)theShooter, transit->vel_x - ((mobileitem*)theShooter)->vel_x, transit->vel_y - ((mobileitem*)theShooter)->vel_y, transit->vel_z - ((mobileitem*)theShooter)->vel_z, 2)))
				{
					if (theShooter->Status.size == AIRSTRUCSIZE && (weapanim->LauncherType & LT_MASK) == LT_MOVEGUN && bob_gunner_known(int(AirStrucPtr(theShooter)->classtype->visible)))
						mvel = (AirStrucPtr(theShooter)->nationality == NAT_LUF) ? 8110000 : 7470000;
					if (	(theShooter->Status.size>=MOBILESIZE)
						&&	((weapanim->LauncherType & LT_MASK) != LT_MOVEGUN)	)
					{
						if (theShooter->Status.size>=AIRSTRUCSIZE)
						{
							AirStrucPtr AC = (AirStrucPtr)theShooter;
							AC->CalcBulletVel(mvel, weappos.X, weappos.Y, weappos.Z, velx, vely, velz);
							hdg = AC->hdg;
							pitch = AC->pitch;
						}
						else
						{
							Float	sin_ang,cos_ang;
							Float	totalvel = Float(theShooter->vel_ + mvel);

							muzPitch += (SWord) theShooter->pitch;

							hdg = theShooter->hdg;
							pitch = (Angles) muzPitch;
							Math_Lib.high_sin_cos(pitch,sin_ang,cos_ang);

							vely = totalvel * sin_ang;
							velh = totalvel * cos_ang;

							Math_Lib.high_sin_cos(hdg,sin_ang,cos_ang);

							velx = velh * sin_ang;
							velz = velh * cos_ang;

							vel = totalvel;
						}
					}
					else
					{
						vel = transit->vel_;
						vely = transit->vel_y;
						velx = transit->vel_x;
						velz = transit->vel_z;
						hdg = transit->hdg;
						pitch = transit->pitch;
					}

#if BOB_LINUX
					if (mcode == MOBILE_BULLET)
						bdg_disperse(velx, vely, velz, theShooter, (weapanim->LauncherType & LT_MASK) == LT_MOVEGUN);
#endif
					Bool	isArmed;
					if (transit->Status.deadtime)
						isArmed = FALSE;
					else
						isArmed = TRUE;

					LaunchSuperLauncher(theShooter,
										theShape,
										theLifetime+Math_Lib.rnd(30)|3,
										mcode,
										weappos,
										hdg,
										pitch,
										velx,
										vely,
										velz,
										SLong(vel),
										transit->nationality,
										index,			
										index2,
										adptr->delay,
										clonesleft,
										adptr->lnchtype,
										world,
										isArmed);

					if (bob_trace_guns() && theShooter->Status.size == AIRSTRUCSIZE)
						fprintf(stderr, "[gunc] t=%d type=%d lt=%d muz=%ld left=%d stores=%d\n", int(View_Object->TimeOfDay()), int(AirStrucPtr(theShooter)->classtype->visible), int(weapanim->LauncherType & LT_MASK), long(mvel), int(clonesleft), int(weapanim->LoadedStores));
					if (	(theShooter->Status.size == AIRSTRUCSIZE)
						&&	((weapanim->LauncherType & LT_MASK) != LT_MOVEGUN)	)
						weapanim->LoadedStores-=bob_gun_rounds(int(AirStrucPtr(theShooter)->classtype->visible), (weapanim->LauncherType & LT_MASK) == LT_CANNON, AirStrucPtr(theShooter)->classtype->noGuns);
					else if (theShooter->Status.size == AIRSTRUCSIZE && bob_gunner_known(int(AirStrucPtr(theShooter)->classtype->visible)))
						weapanim->LoadedStores-=bob_gunner_rounds(int(AirStrucPtr(theShooter)->classtype->visible));
					else
						weapanim->LoadedStores--;
				}
				else
					ClearGunFlash(theShooter);
			}
			else
				ClearGunFlash(theShooter);
		}
		else
			ClearGunFlash(theShooter);

		transit->isOwned = 0;

		AddTransientItemToDeadList(transit);
	}
}

void	TransObj::MobileNapalm(TransientItemPtr transit, WorldStuff& world)
{
	SLong	timeleft = transit->LaunchTime;

	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;
	}
	else
	{
		TransientItemPtr newitem = SimplifiedSpriteLaunch(	transit,
															NAPBLB,
															240,
															MOBILE_BURNIT);

		if (newitem)
		{
			Three_Dee.pMigLand->GetShadowAngles(newitem->World,newitem->hdg,newitem->pitch,newitem->roll);

			newitem->Status.deadtime = (UByte)transit->Status.deadtime;
			newitem->Target = transit->Target;
			newitem->Launcher = transit->Launcher;
			newitem->pitch = transit->pitch;
			newitem->TransRandom = 50 << 8;
			newitem->TransRandom |= 240;
			newitem->hdg = transit->hdg;
			AddTransientItemToWorld(newitem,world);
		}

		AddTransientItemToDeadList(transit);
	}
}

void TransObj::MobileDoDamage(TransientItemPtr transit,WorldStuff& world)
{

	if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)			
		transit->LaunchTime=0;
	else
	{
		if ((transit->LaunchTime & 0x04)==0)
		{
			if (transit->Status.deadtime == 0)					
			{
				ItemPtr		hititem;
				Coords3D	hitcoords;
				int		gindex;

				ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(transit->shape);
				if (sdptr->AnimDataSize == MISSILEANIM)
				{
					MissileAnimData*	adptr = (MissileAnimData*) transit->Anim;
					if (adptr->hitstrength)
					{
						adptr->frameno = transit->TransRandom;

						hititem=BoxCol::NineSectorCol(transit,hitcoords,gindex);
						if (hititem)
						{
							MinAnimData*	mad = (MinAnimData*) BoxCol::HitAdptr();
							DeathTollLink*	pDToll = PORT_H2P(DeathTollLink*, adptr->lastmissile);

							if (mad)
							{
								DeathTollLink*	pNewToll = new DeathTollLink(mad,pDToll);
								if (pNewToll)
								{
									mad->IsBullied = 1;
									adptr->lastmissile = PORT_P2H(pNewToll);
									adptr->pad = 8;
								}

								if (transit->TransRandom==Timer_Code.FRAMETIME)
								{
									SLong	absorbstrength = (adptr->hitstrength * 3)>>2;

									if (absorbstrength)
										adptr->hitstrength = absorbstrength;
									else
										adptr->hitstrength = 1;
								}
							}
						}
					}
					else
						hititem=BoxCol::NineSectorCol(transit,hitcoords,gindex);
				}
				else
					hititem=BoxCol::NineSectorCol(transit,hitcoords,gindex);
			}
		}

		transit->TransRandom += Timer_Code.FRAMETIME;
	}

	if (transit->LaunchTime<=0)
	{

		AddTransientItemToDeadList(transit);
	}
}

void TransObj::MobileThuggery(TransientItemPtr transit,WorldStuff& world)
{
	ThugAnimData	*adptr = (ThugAnimData*) transit->Anim;

	if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)			
		transit->LaunchTime=0;
	else
	{
		SWord	ptime, ntime;
		Bool	scared = TRUE;

		ptime = adptr->prevcount;
		ntime = adptr->nextcount;

		if ((transit->LaunchTime & 0x04)==0)
		{
			GrpMinAnimData*	mad=NULL;
			ItemPtr			theVictim = (ItemPtr)transit->Target;

			if (transit->TransRandom && (ptime < 16))
			{
				transit->uniqueID.changed = TRUE;
				transit->World.X = adptr->pXPos;
				transit->World.Y = adptr->pYPos;
				transit->World.Z = adptr->pZPos;
				transit->TransRandom = 0;
				scared = FALSE;

				animptr	tmpanim = theVictim->Anim;
				tmpanim += adptr->panimoff;

				mad = (GrpMinAnimData*) tmpanim;
			}
			else
			{
				if (ntime < 16)
				{
					transit->uniqueID.changed = TRUE;
					transit->World.X = adptr->nXPos;
					transit->World.Y = adptr->nYPos;
					transit->World.Z = adptr->nZPos;
					transit->TransRandom = 1;
					scared = FALSE;
				
					animptr	tmpanim = theVictim->Anim;
					tmpanim += adptr->nanimoff;
		
					mad = (GrpMinAnimData*) tmpanim;
				}
			}

			if (!scared && (mad->itemstate != DEAD))
			{
				itemptr		hititem;

				hititem=BoxCol::SpecificCollision(transit,theVictim);
			}
		}

		ptime -= Timer_Code.FRAMETIME;
		ntime -= Timer_Code.FRAMETIME;
		if (ptime < 0)
			ptime = 0;

		if (ntime < 0)
			ntime = 0;

		adptr->prevcount = ptime;
		adptr->nextcount = ntime;
	}

	if (transit->LaunchTime<=0)
		AddTransientItemToDeadList(transit);
}

void TransObj::MobileSmallThug(TransientItemPtr transit,WorldStuff& world)
{
	ThugAnimData	*adptr = (ThugAnimData*) transit->Anim;

	if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)			
		transit->LaunchTime=0;
	else
	{
		if ((transit->LaunchTime & 0x04)==0)
		{
			animptr	tmpanim = transit->Target->Anim;
			tmpanim += adptr->panimoff;
			MinAnimData*	mad = (MinAnimData*) tmpanim;

			if (mad->itemstate != DEAD)
			{
				itemptr		hititem;

				hititem=BoxCol::SpecificCollision(transit,transit->Target);
			}
			else
				transit->LaunchTime = 0;
		}
	}

	if (transit->LaunchTime<=0)
		AddTransientItemToDeadList(transit);
}

void MoveAirStruc::AutoSpiral2Ground(WorldStuff& world)
{
	SLong	groundheight;

	Trans_Obj.GAndFriction((mobileitem* )this,OrdinaryDrag);

	groundheight = Trans_Obj.GetGroundLevel(*this);
	if (World.Y<=groundheight)
	{
		World.Y = groundheight;
		Trans_Obj.LandedEffect(*this,_Collide.NOSE_TOUCH);
	}
	else
	{
		SWord	lstate,rstate;	
		UWord	rollstep = ANGLES_5Deg;

		if (SHAPESTUFF.GetShapePtr(this->shape)->AnimDataSize == AIRCRAFTANIM)
		{
			AircraftAnimData*	adptr = (AircraftAnimData *)Anim;

			lstate = adptr->LEFTWINGIN;
			rstate = adptr->RIGHTWINGIN;
		}
		else
		{
			SimpleAircraftAnimData*	adptr = (SimpleAircraftAnimData *)Anim;

			lstate = adptr->LEFTWINGIN;
			rstate = adptr->RIGHTWINGIN;
		}

		if (lstate > rstate)
			rollstep = (rollstep * lstate)/BS_DEAD;
		else
			rollstep = (-rollstep * rstate)/BS_DEAD;

		roll = (Angles) (roll + rollstep);

		_Miles.PlayLooped((FileNum) FIL_SFX_FIREBURN_LOOP, (ItemBasePtr) *this);
	}
}

void TransObj::GAndFriction(mobileitem* itm,SWord dragfactor,SWord dragfacy)
{

	if (dragfactor)
	{
		Float	vx = Float(itm->vel_x);
		Float	vy = Float(itm->vel_y);
		Float	vz = Float(itm->vel_z);
		Float	temp;
		Float	frametime = Float(Timer_Code.FRAMETIME);
		Float	realdrag = frametime * Float(dragfactor);

		realdrag /= 1e11;

		temp = vx*vx*realdrag;
		if (itm->vel_x > 0)
			temp *= -1.;

		vx += temp;

		temp = vy*vy*realdrag;
		if (itm->vel_y > 0)
			temp *= -1.;

		vy += temp - (1000.0 * frametime);

		temp = vz*vz*realdrag;
		if (itm->vel_z > 0)
			temp *= -1.;

		vz += temp;

		itm->vel_x = vx;
		itm->vel_y = vy;
		itm->vel_z = vz;

	}
	else
		itm->vel_y -= (1000 * Timer_Code.FRAMETIME);

	ApplyVelocities(itm);
}

void TransObj::GAndFrictionFixedPitch(mobileitem* itm,SWord dragfactor,SWord dragfacy)
{

	SLong ftime = Timer_Code.FRAMETIME;
	if (dragfactor)
	{
		Float	vx = Float(itm->vel_x);
		Float	vy = Float(itm->vel_y);
		Float	vz = Float(itm->vel_z);
		Float	temp;
		Float	frametime = Float(ftime);
		Float	realdrag = frametime * Float(dragfactor);
		realdrag /= 1e11;
		temp = vx*vx*realdrag;
		if (itm->vel_x > 0)
			temp *= -1.;
		vx += temp;

		temp = vy*vy*realdrag;
		if (itm->vel_y > 0)
			temp *= -1.;
		vy += temp - (1000.0 * frametime);
		temp = vz*vz*realdrag;
		if (itm->vel_z > 0)
			temp *= -1.;
		vz += temp;
		itm->vel_x = vx;
		itm->vel_y = vy;
		itm->vel_z = vz;

		frametime *= 0.0001;
		vx *= frametime;
		vy *= frametime;
		vz *= frametime;

		itm->World.X += vx;
		itm->World.Y += vy;
		itm->World.Z += vz;
	}
	else
	{
		itm->vel_y -= (1000 * ftime);
		itm->World.X += (itm->vel_x * ftime) / 10000;
		itm->World.Y += (itm->vel_y * ftime) / 10000;
		itm->World.Z += (itm->vel_z * ftime) / 10000;
	}
#ifdef	_AUTOHDG_
	itm->hdg   = Math_Lib.arctan(itm->vel_z, itm->vel_x);
#endif
}															

void TransObj::NoGravityAndFriction(mobileitem* itm,SWord dragfactor)
{
	
	ApplyVelocities(itm);
}

void TransObj::AddWindDrift(item* itm)
{

	SLong	height = itm->World.Y;
	SLong	vx, vy, vz;

	if (MissManCampSky().GetWind(height,vx,vy,vz))
	{
		itm->World.X += vx * Timer_Code.FRAMETIME / 10000;
		itm->World.Z += vz * Timer_Code.FRAMETIME / 10000;
	}

	itm->uniqueID.changed = TRUE;
}

void TransObj::ApplyVelocities_HdgPitch(mobileitem* itm)
{
	SWord frametime = Timer_Code.FRAMETIME;
	itm->World.X += (itm->vel_x * frametime) / 10000;
	itm->World.Y += (itm->vel_y * frametime) / 10000;
	itm->World.Z += (itm->vel_z * frametime) / 10000;
#ifdef	_AUTOHDG_
	itm->hdg   = Math_Lib.arctan(itm->vel_x, itm->vel_z);
#endif

#ifdef	_AUTOPITCH_
	Float	vx = Float(itm->vel_x);
	Float	vz = Float(itm->vel_z);

	vx*=vx;
	vz*=vz;

	SLong	velhori = FSqrt(vx+vz);

	itm->pitch = Math_Lib.arctan(itm->vel_y, velhori);
#endif
	itm->uniqueID.changed = TRUE;
	
}

void TransObj::ApplyVelocities(mobileitem* itm)
{
	SWord frametime = Timer_Code.FRAMETIME;
	itm->World.X += (itm->vel_x * frametime) / 10000;
	itm->World.Y += (itm->vel_y * frametime) / 10000;
	itm->World.Z += (itm->vel_z * frametime) / 10000;

#ifdef	_AUTOPITCH_
	Float	vx = Float(itm->vel_x);
	Float	vz = Float(itm->vel_z);

	vx*=vx;
	vz*=vz;

	SLong	velhori = FSqrt(vx+vz);

	itm->pitch = Math_Lib.arctan(itm->vel_y, velhori);
#endif
	itm->uniqueID.changed = TRUE;
}

void TransObj::MissileHitSomething(	itemptr			hititem,
									TransientItemPtr	missile,
									WorldStuff&			world,
									SByte				groupindex)
{
}

MATHABLE(BitStates);
void TransObj::GeneralAircraftDammage(AirStruc* ac,
										WorldStuff& worldptr,
										Bool	blowup,
										itemptr	hitter)
{

}

void TransObj::DirectAircraftDamage(AirStruc* ac,WorldStuff& worldptr, BitStates state, BitFlags whichbit)
{
}

void TransObj::SetAircraftDammage(	AirStruc*	ac,
									WorldStuff& worldptr,
									BitFlags	whichbit,	
									BitStates	whatstate,
									Bool		noanim,
									Bool		nomovecode,
									Bool		blowup,
									Bool		sendpacket)

{
}

void	TransObj::AcDamageEffects(AirStruc*	ac, BitFlags	whichbit, BitStates	whatstate,WorldStuff&	worldptr)
{
}

void TransObj::KillLauncher(itemptr launcher,ItemPtr killer,WorldStuff& world,SByte	gindex,Coords3D*	hitcoords,Bool	airtoair)
{
	if (launcher->Status.size==AirStrucSize)
	{
		AirStrucPtr	ac = (AirStrucPtr) launcher;
		if (!ac->fly.numinsag && (gindex==-1))
		{
			if (ac == Persons2::PlayerSeenAC)
				_Miles.StopEngine();

			Squad_Diary.SetKilledAC(ac,ac->Anim);

			if (Manual_Pilot.DeathSequenceOverride(ac,AUTO_SPIRAL2GROUND)==TRUE)
			{

				if (_DPlay.Implemented || _Replay.Record)
				{

					if (launcher==Persons2::PlayerSeenAC || killer==Persons2::PlayerSeenAC)
					{
						_DPlay.NewKillLauncher(ac->uniqueID.count);
					}
				}
				else
				{
					SHAPE.DetatchAllVapourStreams(ac);
					ExplodeAC(ac,killer,world);
				}
			}
			
			Squad_Diary.UpdateKilledAC();
		}
		else
		{
			ShapeNum	shapehit = ac->shape;
			animptr		adptr = ac->Anim;
			Coords3D	pos;

			SHAPE.SimpleGroupItemAnim(adptr,shapehit,gindex,pos);

			Squad_Diary.SetKilledAC(ac,adptr);

			Coords3D	oldPos = ac->World;
			ac->World = pos;

			LaunchBigExplosion(ac,world,shapehit);

			ac->World = oldPos;

			MinAnimData*	mad = (MinAnimData*)adptr;
			mad->itemstate = DEAD;
			mad->IsInvisible = 1;

			Squad_Diary.UpdateKilledAC();
		}
	}
}

void	TransObj::ReloadWeapons(AirStrucPtr	ac)
{
	MoveGunAnimData*	adptr = (MoveGunAnimData*) ac->Anim;
	WeapAnimData*	weapon;
	int				index;

	if (ac->classtype->aerobaticfactor != AEROBATIC_LOW)
	{
		weapon = adptr->weaponlaunchers;
		for (index=0; index < adptr->nolaunchers; index++)
		{
			if (weapon)
			{
				if (weapon->LauncherType < LT_FUEL)
					weapon->LoadedStores = weapon->Stores;

				weapon++;
			}
		}
	}
	else
	{
		weapon = adptr->weaponlaunchers;
		for (index=0; index < adptr->nolaunchers; index++)
		{
			if (	weapon
				&&	((weapon->LauncherType & LT_MASK)==LT_BULLET)	)
				weapon->LoadedStores = weapon->Stores;

			weapon++;
		}
	}

	if (ac==Persons2::PlayerSeenAC)
	{
		PolyPitAnimData*	padptr = (PolyPitAnimData*)ac->Anim;
		for (index=0; index < adptr->nolaunchers; index++)
			padptr->prevammo[index] = padptr->weaponlaunchers[index].LoadedStores;

		SetTotalAmmo(ac);
	}

	if (!Save_Data.gamedifficulty[GD_UNLIMITEDARM])
		SHAPE.ReloadMassAndDrag(ac);

	ClearGunFlash(ac);
}

Bool	TransObj::DumpFuel(AirStrucPtr	ac, WorldStuff& world, Bool byaccident)
{
	SLong	xpos, ypos, zpos;
	AircraftAnimData*	adptr = (AircraftAnimData*) ac->Anim;
	WeapAnimData*	weapon;
	int	index;
	ULong	mvel;
	UWord	mdelay,mburst;
	int	failchance;
	Bool	alreadydumped = ac->weap.FuelDumped;

	for (index=0; index < MAX_WEAP_LAUNCHERS; index++)
	{
		weapon = &adptr->weaponlaunchers[index];
		if (weapon && (weapon->LauncherType == LT_FUEL))
		{
			weapon = SHAPE.GetWeaponLauncher(ac,index,xpos,ypos,zpos,mvel,mdelay,mburst,LT_FUEL);
			if (weapon && weapon->LoadedStores && weapon->stationshape)
			{
				if ((ac == Persons2::PlayerSeenAC) || (ac == ac->Leader()))
					failchance = 0;
				else
					failchance = weapon->SubDamage * Math_Lib.rnd();
	
				if (failchance < 1048544)
				{
					if (ac==Persons2::PlayerSeenAC)
					{
						_DPlay.NewBullet(1,index);
					}

					SHAPE.ReduceLauncherLoad(ac,index);
					ac->weap.UseIntFuel = TRUE;
					ac->weap.FuelDumped = TRUE;

					_Miles.PlayOnce (FIL_SFX_JETTISON_FUEL, (ItemBasePtr) ac,96);
					LaunchWeapon(false,ac,weapon,index,xpos,ypos,zpos,world,mvel,TRUE);
					weapon->LoadedStores = 0;
				}
				else
				{
					if (!byaccident && ac->PlayerInGroup())
					{
						{}
						{}
						ac-> BreakForm();
						ac->waypoint = NULL;
						ac->movecode = AUTO_FOLLOWWP;
						ac->information = IF_OUT_POS;
						ac->manoeuvretime = 0;
					}
				}
			}
		}
	}

	return(alreadydumped);
}

void	TransObj::DumpWeapons(AirStrucPtr	ac, WorldStuff& world)
{
	if (ac->fly.numinsag || (ac==Persons2::PlayerGhostAC))
		return;

	if (	!Save_Data.gamedifficulty[GD_UNLIMITEDARM]
		||	(ac != Persons2::PlayerSeenAC)	)
	{
		SLong	xpos, ypos, zpos;
		AircraftAnimData*	adptr = (AircraftAnimData*) ac->Anim;
		WeapAnimData*	weapon;
		int	index;
		ULong	mvel;
		UWord	mdelay,mburst;
		int		failchance;
		SLong	noLaunchers = adptr->nolaunchers;

		for (index=0; index < noLaunchers; index++)
		{
			weapon = &adptr->weaponlaunchers[index];
			if (weapon)
			{
				if ((weapon->LauncherType & LT_MASK) == LT_ROCKET)
				{
					failchance = weapon->SubDamage * Math_Lib.rnd();
					if (failchance < 1048544)
					{
						weapon = SHAPE.GetWeaponLauncher(ac,index,xpos,ypos,zpos,mvel,mdelay,mburst,LT_ROCKET);
						if (weapon && weapon->LoadedStores)
						{
							if (ac==Persons2::PlayerSeenAC)
							{
								_DPlay.NewBullet(1,index);
							}

							_Miles.PlayOnce (FIL_SFX_JETTISON_FUEL, (ItemBasePtr) ac,96);

							SHAPE.ReduceLauncherLoad(ac,index,weapon->LoadedStores);
							while (weapon->LoadedStores)
							{
								LaunchWeapon(false,ac,weapon,index,xpos,ypos,zpos,world,mvel,mdelay,TRUE);
								
								weapon = SHAPE.GetWeaponLauncher(ac,index,xpos,ypos,zpos,mvel,mdelay,mburst,LT_ROCKET);
								if (!weapon)
									break;
							}
							ac->weap.StoresDumped = TRUE;
						}
					}
				}
			}
		}

		for (index=0; index < noLaunchers; index++)
		{
			weapon = &adptr->weaponlaunchers[index];
			if (weapon)
			{
				if ((weapon->LauncherType & LT_MASK) == LT_BOMB)
				{
					failchance = weapon->SubDamage * Math_Lib.rnd();
					if (failchance < 1048544)
					{
						weapon = SHAPE.GetWeaponLauncher(ac,index,xpos,ypos,zpos,mvel,mdelay,mburst,LT_BOMB);
						if (weapon && weapon->LoadedStores)
						{
							if (ac==Persons2::PlayerSeenAC)
							{
								_DPlay.NewBullet(1,index);
							}

							_Miles.PlayOnce (FIL_SFX_JETTISON_FUEL, (ItemBasePtr) ac,96);

							SHAPE.ReduceLauncherLoad(ac,index,weapon->LoadedStores);
							while (weapon->LoadedStores)
							{
								LaunchWeapon(false,ac,weapon,index,xpos,ypos,zpos,world,mvel,mdelay,TRUE);
							}
						}
					}
				}
			}
		}

		for (index=0; index < noLaunchers; index++)
		{
			weapon = &adptr->weaponlaunchers[index];
			if (weapon)
			{
				if ((weapon->LauncherType & LT_MASK) == LT_NAPALM)
				{
					failchance = weapon->SubDamage * Math_Lib.rnd();
					if (failchance < 1048544)
					{
						weapon = SHAPE.GetWeaponLauncher(ac,index,xpos,ypos,zpos,mvel,mdelay,mburst,LT_NAPALM);
						if (weapon && weapon->LoadedStores)
						{
							if (ac==Persons2::PlayerSeenAC)
							{
								_DPlay.NewBullet(1,index);
							}

							_Miles.PlayOnce (FIL_SFX_JETTISON_FUEL, (ItemBasePtr) ac,96);

							SHAPE.ReduceLauncherLoad(ac,index,weapon->LoadedStores);
							while (weapon->LoadedStores)
							{
								LaunchWeapon(false,ac,weapon,index,xpos,ypos,zpos,world,mvel,mdelay,TRUE);
							}
						}
					}
				}
			}
		}
	}
}

SLong	TransObj::ReActivateStation(AirStrucPtr	ac, ULong &muzVel, UWord &ammotot, UWord	&muzdelay, SWord& ammoGone, SWord& cannonGone, WorldStuff& world, Bool isUnarmed)
{
	SLong	retval=-1;

	ammoGone = cannonGone = 0;
	if (ac->weap.weapontype != MINWEAP)
	{
		LnchrType			currentweapon;
		SLong				xpos, ypos, zpos;							
		SLong				usexpos, useypos, usezpos;							
		WeapAnimData*		weapon;
		WeapAnimData*		useweapon;
		AircraftAnimData*	adptr = (AircraftAnimData*) ac->Anim;
		SLong				currindex = adptr->currweapindex;
		SLong				index = -1;
		SLong				highestammo = 0;
		ULong				mvel;
		UWord				mdelay,mburst;
		SWord				foundWeap,noAmmo;

		foundWeap = noAmmo = 0;
		ammotot = 0;
		muzdelay = 5;
		muzVel = 0;
		useweapon = NULL;
		currentweapon = (LnchrType) (ac->weap.weapontype & LT_MASK);
		if (currentweapon == LT_ANYWEAPON)
		{
			if (ac->weap.weapontype == SByte(LT_AWBULLET))
			{
				currentweapon = LT_BULLET;
				ac->weap.weapontype = LT_AWCANNON;
			}
			else
			{
				currentweapon = LT_CANNON;
				ac->weap.weapontype = LT_AWBULLET;
			}
		}

		index = 0;
		while (index < adptr->nolaunchers)
		{
			weapon = SHAPE.GetWeaponLauncher(ac,index,xpos,ypos,zpos,mvel,mdelay,mburst,currentweapon);
			if (weapon)
			{
				foundWeap++;
				ammotot += weapon->LoadedStores;
				if (weapon->LoadedStores > highestammo)	
				{
					highestammo = weapon->LoadedStores;
					useweapon = weapon;
					usexpos = xpos;
					useypos = ypos;
					usezpos = zpos;
					currindex = index;
					muzdelay = mdelay;
					muzVel = mvel;
				}
				else
					noAmmo++;
			}
			index++;
		}

		if (useweapon)
		{
			if (ac==Persons2::PlayerSeenAC)
			{
				_DPlay.NewBullet(1,currindex);
				if (!_Replay.Record && Save_Data.gamedifficulty[GD_GUNCAMERAONTRIGGER])
				{

					_Replay.DelayedWeapon=currindex;
				}

			}

			retval = currindex;
			ammoGone = LaunchWeapon(false,ac,useweapon,currindex,usexpos,useypos,usezpos,world,muzVel,muzdelay,isUnarmed);
			ammotot -= ammoGone;		

			if (currentweapon == LT_CANNON)
				cannonGone = ammoGone;
		}
		else
		{
			retval = -1;
			if (	(noAmmo == foundWeap)
				&&	Save_Data.gamedifficulty[GD_UNLIMITEDARM]	)
			{
				if (!(_DPlay.Implemented && ac->weap.weapontype==LT_BOMB))
				{
					ReloadWeapons(ac);
				}
			}
		}

		adptr->currweapindex = currindex;
	}
	else
	{
		retval = -1;
	}

	return(retval);
}

void	TransObj::WeaponSearch(AirStrucPtr	ac, WeapSearchType	direction, Bool wrap)
{
	WeapAnimData*	weapon;
	SLong			index, currtype, nextval, thisval;
	SLongP			botptr,topptr;
	AircraftAnimData*	adptr = (AircraftAnimData*) ac->Anim;
	Bool			isOk = FALSE;
	bool			candisarm = false;
	SLong			defaultweap;

	currtype = MINWEAP;
	if (direction == Go_Instant)
	{
		currtype = ac->weap.weapontype - 1;
		nextval = ac->weap.weapontype + 1;

		botptr = &currtype;
		topptr = &nextval;
	}
	else
	{
		candisarm = true;
		if (ac->weap.weapontype != MINWEAP)
			currtype = UByte(ac->weap.weapontype);

		if (direction == Go_Forward)
		{
			botptr = &currtype;
			topptr = &nextval;
			nextval = MAXWEAP;

			defaultweap = LT_ANYWEAPON;
		}
		else
		{
			botptr = &nextval;
			topptr = &currtype;
			nextval = MINWEAP;

			defaultweap = MINWEAP;
		}
	}

	for (index=0; index < MAX_WEAP_LAUNCHERS; index++)
	{
		weapon = &adptr->weaponlaunchers[index];
		if (weapon)
		{
			thisval = weapon->LauncherType;
			if (thisval < MAXWEAP)
			{
				if (	(thisval > *botptr)
					&&	(thisval < *topptr)	)
					nextval = thisval;
			}
		}
	}

	if (	(nextval > MINWEAP)
		&&	(nextval < MAXWEAP)	)
		isOk = TRUE;
	else
	{
		if (candisarm)
		{
			if (!wrap)
			{
				if (	((currtype & LT_MASK) > LT_BULLET)
					||	(defaultweap==MINWEAP)	)
				{
					isOk = TRUE;
					nextval = defaultweap;
				}
			}
			else
			{
				if (	(	((currtype & LT_MASK) > LT_BULLET)
						 &&	(currtype != defaultweap)	)
					||	(defaultweap==MINWEAP)	)
				{
					isOk = TRUE;
					nextval = defaultweap;
				}
				else
				{
					if (defaultweap!=MINWEAP)
					{
						int		minVal = LT_MASK;
						
						isOk = TRUE;
						nextval = MINWEAP;

						weapon = adptr->weaponlaunchers;
						for (index=0; index < adptr->nolaunchers; index++)
						{
							if (weapon->LauncherType < minVal)
								minVal = weapon->LauncherType;

							weapon++;
						}

						if (minVal != LT_MASK)
							nextval = minVal;
					}
				}
			}
		}
		else
		{
			if (wrap)
			{
				isOk = TRUE;
				nextval = adptr->weaponlaunchers[0].LauncherType;
			}
		}
	}

	if (isOk)
	{
		ac->weap.weapontype = nextval;

		if (ac == Manual_Pilot.ControlledAC2)
		{
			PolyPitAnimData*	ppitanim = (PolyPitAnimData*) adptr;
			UWord				ammoleft = 0;

			for (index=0; index < MAX_WEAP_LAUNCHERS; index++)
			{
				weapon = &adptr->weaponlaunchers[index];
				if (weapon && (weapon->LauncherType == nextval))
					ammoleft += weapon->LoadedStores;
			}

			ppitanim->acgunammoleft = ammoleft;
			ppitanim->acprevammoleft = ammoleft;

			if (direction != Go_Instant)
			{
				_DamageChat.SayWeapon(nextval);
				_Miles.PlaySample(FIL_SFX_OFFICE_BUTTON3,(ItemPtr)NULL,256);
			}

			SetTotalAmmo(ac);
		}									

	}
	else
	{
		if (ac==Manual_Pilot.ControlledAC2)
			_DamageChat.SayWeapon(ac->weap.weapontype);
	}

	ClearGunFlash(ac);
}

#ifndef	NDEBUG
static	rotitem	duff_Launcher;
#endif

void TransObj::ControlKeybWeap(AirStrucPtr ac,WorldStuff& world)
{
	if (	ac
		&& (ac->movecode != AUTO_RESURRECT)	)
	{
		WeapAnimData*	weapon;
		SLong			xpos, ypos, zpos;
		UByte			index;
		UWord			thisstore;
		SWord			frametime = Timer_Code.FRAMETIME;
		PolyPitAnimData*	adptr = (PolyPitAnimData *)ac->Anim;
		UWord			mdelay;
		UWord			ammoleft;

		if (adptr->itemstate >= DYING)
			return;

			SHAPE.CalcRadarRange(ac);

		if (Persons2::PlayerSeenAC->classtype->aerobaticfactor != AEROBATIC_LOW)
		{
			if (Key_Tests.KeyPress3d(LASTWEAPON))					
				WeaponSearch(ac,Go_Backward);

			if (Key_Tests.KeyPress3d(NEXTWEAPON))
				WeaponSearch(ac,Go_Forward);

			if (Key_Tests.KeyPress3d(CYCLETHROUGHWEAPONS))
				WeaponSearch(ac,Go_Forward,TRUE);

			if (Key_Tests.KeyPress3d(DUMPWEAPONS))
				DumpWeapons(ac,world);

#ifndef	NDEBUG
			static	bool	poop = false;
			if (!Three_Dee.shapecheat)
			{
#endif
				if(Key_Tests.KeyPress3d(DROPBOMB))
				{

					{
						if(ac->fly.pModel->BombingPhase == 1)
							ac->fly.pModel->BombingPhase = 2;

						ac->ai.ManStep = 15;

						SLong	oldweaptype = ac->weap.weapontype;

						ac->weap.weapontype = LT_BOMB;

						SLong	wpindex = ActivateStation(ac,ammoleft,mdelay,world);
						if (wpindex == -1)
						{
							_Miles.PlaySample (FIL_SFX_GUN_CLICK4, (ItemBasePtr) ac,64);
						}
						else
						{
							if (_DPlay.Implemented && _DPlay.GameType<DPlay::COMMSQUICKMISSION)
							{

								ac->ai.desiredturn=0;
							}
							adptr->lastweapindex = wpindex;	
						}

						ac->weap.weapontype = oldweaptype;
					}
				}
#ifndef	NDEBUG
			}
#endif			
		}
			
		AirStrucPtr	buddy;

		if (	Key_Tests.KeyPress3d(RELOADWEAPON))
		{
			if (!(_DPlay.Implemented && _DPlay.GameType<DPlay::COMMSQUICKMISSION))
			{
				ReloadWeapons(ac);
			}

#ifdef	_DEADGUN_
			adptr->weaponlaunchers[1].LauncherType = LT_CONTACT;
#endif
		}

		if (Key_Tests.KeyPress3d(VOICETOGGLE))
		{
			if (Save_Data.gamedifficulty[GD_NOPLAYERVOICE])
				Save_Data.gamedifficulty %= GD_NOPLAYERVOICE;
			else
				Save_Data.gamedifficulty |= GD_NOPLAYERVOICE;
		}

		KeyVal3D secondaryfirekey=SHOOT;
		if (SHAPE.UsingRearGunner() && View_Object && View_Object->InCockpit())
			secondaryfirekey=MENUSELECT;

		{
			static int _ftn = 0;
			if (getenv("BOB_TRACE_FIRE") && _ftn < 20) {
				bool k1 = Key_Tests.KeyPeek3d(SHOOT), k2 = Key_Tests.KeyPeek3d(secondaryfirekey);
				if (k1 || k2 || (_ftn == 0)) { _ftn++;
					fprintf(stderr, "[fire] KeyPress3d(SHOOT)=%d secondary=%d ShootDelay=%ld frametime=%ld\n",
					        (int)k1, (int)k2, (long)ac->weap.ShootDelay, (long)frametime);
					fflush(stderr); }
			}
		}
		if (Key_Tests.KeyPress3d(SHOOT) || Key_Tests.KeyPress3d(secondaryfirekey))
		{
#ifdef BOB_LINUX
			if (getenv("BOB_TRACE_FIRE")) {
				static long n = 0; static SLong first = -1;
				PolyPitAnimData* _mad = (PolyPitAnimData*)ac->Anim;
				SLong now = _mad ? (SLong)_mad->acgunammoleft : -1;
				if (first < 0) first = now;
				if (n < 6 || (n % 200) == 0)
					fprintf(stderr, "[fire] GATE PASSED #%ld gunammo=%ld (started %ld, spent %ld)\n",
					        n, (long)now, (long)first, (long)(first - now)), fflush(stderr);
				n++;
			}
#endif
			ClearWeaponChain(ac);
			SLong	timeleft = ac->weap.ShootDelay-frametime;
			if (timeleft<0)
			{
				if (Save_Data.gamedifficulty[GD_GUNCAMERAONTRIGGER] && !_DPlay.Implemented && !_Replay.Record)
				{
					if (Persons2::PlayerSeenAC->classtype->aerobaticfactor != AEROBATIC_LOW)
					{
						_Replay.StartRecordFlag=TRUE;
						_Replay.guncameradelay=BULLETDELAY;
					}
				}

				SLong	wpindex = ActivateStation(ac,ammoleft,mdelay,world);
				if (wpindex == -1)
				{
					_Miles.PlaySample (FIL_SFX_GUN_CLICK4, (ItemBasePtr) ac,64);
					_Miles.StopShooting();

					if (WeaponID(ac->weap.weapontype) == LT_BULLET)
						adptr->gunshooting = 0;
					else
						adptr->cannonshooting = 0;
				}
				else
				{
					adptr->lastweapindex = wpindex;
					if (ac->classtype->aerobaticfactor == AEROBATIC_LOW)
					{
						SHAPE.ShootFin(ac,&adptr->FINLEFT,false);
						SHAPE.ShootFin(ac,&adptr->FINRIGHT,true);
					}
				}

				if (_Replay.guncameradelay<BULLETDELAY)
					_Replay.guncameradelay=BULLETDELAY;

				adptr->acgunammoleft = ammoleft;
				adptr->acprevammoleft = ammoleft;
				timeleft = mdelay;
				if (bob_gunner_known(int(ac->classtype->visible)) && SHAPE.UsingRearGunner())
					timeleft = 8;
			}
			ac->weap.ShootDelay = timeleft;
		}
		else
		{
			if (Key_Tests.KeyHeld3d(SHOOT) || Key_Tests.KeyHeld3d(secondaryfirekey))
			{
				if ((ac->weap.weapontype & LT_MASK) != LT_BOMB)
				{
					if (Save_Data.gamedifficulty[GD_GUNCAMERAONTRIGGER] && !_DPlay.Implemented && !_Replay.Record)
					{
						if (Persons2::PlayerSeenAC->classtype->aerobaticfactor != AEROBATIC_LOW)
						{
							_Replay.StartRecordFlag=TRUE;
						}
					}

					if (_Replay.guncameradelay<BULLETDELAY)
						_Replay.guncameradelay=BULLETDELAY;

					SLong	timeleft = ac->weap.ShootDelay-frametime;
					if (timeleft<0)
					{
						ULong	mvel;
						SWord	ammoGone;
						SWord	cannonGone;

						if (ReActivateStation(ac,mvel,ammoleft,mdelay,ammoGone,cannonGone,world) == -1)
						{
							if (WeaponID(ac->weap.weapontype) == LT_BULLET)
								adptr->gunshooting = 0;
							else
								adptr->cannonshooting = 0;

							ReduceBulkStores(ac,(UByteP)adptr);

							_Miles.StopShooting();

						}
						else
						{
							if (ac->classtype->aerobaticfactor == AEROBATIC_LOW)
							{
								SHAPE.ShootFin(ac,&adptr->FINLEFT,false);
								SHAPE.ShootFin(ac,&adptr->FINRIGHT,true);
							}
						}

						adptr->actotalammoleft -= ammoGone;
						adptr->accannonammoleft -= cannonGone;

						adptr->acgunammoleft = ammoleft;
						timeleft = mdelay;

					}
					ac->weap.ShootDelay = timeleft;
				}
			}
			else
			{
				ReduceBulkStores(ac,(UByteP)adptr);

				adptr->gunshooting = 0;
				adptr->cannonshooting = 0;

				_Miles.StopShooting();
				ac->weap.ShootDelay = 0;
				if (ac->weap.weapforce)
					ac->SetWeaponForce();

				if (_Replay.Record
				&& Save_Data.gamedifficulty[GD_GUNCAMERAONTRIGGER]
				&& !BOB_GUNCAM_ATSTART())
				{
					if (!_Replay.guncameradelay--)
					{
						_Replay.StopRecord(true);
					}
				}
			}
		}
	}
}

void TransObj::TestForItem2Kill(WorldStuff& world)
{
	if (uiddeathitem)
	{
		MinAnimData* adptr;

		UniqueID	tmpuid = (UniqueID )uiddeathitem;

		itemptr		tmpitem;

		mobileitem	launcher;

		tmpitem = (itemptr )MobileItem::currworld->ConvertPtrUID(tmpuid);

		adptr = (MinAnimData *)tmpitem->Anim;

		launcher.World = tmpitem->World;

		switch ((DeathType )deathtype)
		{
			case DT_BigGround:
				LaunchGroundExplosion(launcher,world);
				adptr->itemstate=DEAD;
				break;
			case DT_GroundSmoke:
				LaunchGroundExplosion(launcher,world);
				adptr->itemstate=DEAD;
				break;
			case DT_AirDelay:
				LaunchSmokeTrail((mobileitem* )tmpitem,world);
				break;
			case DT_AirInstant:
				KillLauncher((itemptr )tmpitem,tmpitem,world);
				break;
		}
	}
	uiddeathitem = 0;
	deathtype = 0;
}

void TransObj::PilotedACHit()
{
	TargetSize	tsz = Save_Data.targetsize;
	Save_Data.targetsize = TS_MIN;

#if BOB_LINUX
	if (getenv("BOB_TEST_COLLISIONS")) Save_Data.gamedifficulty |= GD_COLLISIONS;
#endif
	if (	Save_Data.gamedifficulty[GD_COLLISIONS]
		&&	!(Manual_Pilot.ControlledAC2->Status.deadtime)
		&&	(Manual_Pilot.ControlledAC2->classtype->aerobaticfactor != AEROBATIC_LOW)
		&&	(!View_Point ||!((ViewPoint*)View_Point)->Accel())
		&&	(Persons2::PlayerSeenAC->movecode != AUTO_RESURRECT)
		)
	{
		BoxCol::NineSectorColThisPiloted(Manual_Pilot.ControlledAC2);
	}

	Save_Data.targetsize = tsz;
}

void	TransObj::ExecuteAnimation(	ItemPtr				itm,
									UWord				hitshape,
									ItemPtr				hitter,
									HitEffectRecord&	hitstruc,
									WorldStuff&		worldptr)
{



}

#if defined(BOB_LINUX)
#include "bob_period_bombsmoke.h"
#endif
void	TransObj::ExecuteAnimation(	ItemPtr		itm,
									ItemPtr		theShooter,
									UWord		hitshape,
									Coords3D	hitCoords,
									WorldStuff&	worldptr,
									SLong		val,
									SLong		randval,
									UByteP		weapptr,
									Coords3D	hitterCoords,
									Coords3D	grpCoords,
									SLong		damagestrength,
									SByte		groupindex)
{
	DeathNum	animnum = (DeathNum) val;
	ShapeNum	shapehit = (ShapeNum)hitshape;
	Coords3D	oldcoords = itm->World;
	mobileitem*		hitpositm = (mobileitem*) itm;
	SLong		grounddist;

	hitpositm->World = hitCoords;
#if defined(BOB_LINUX)
	{
		const int k = (int)animnum;
		bob_bombsmoke_event(hitCoords.X, hitCoords.Y, hitCoords.Z,
			(k == ANIM_BIGEXPLOSION || k == ANIM_BIGFIRE || k == ANIM_BIGCOLLAPSE || k == ANIM_BIGCOLLAPSEEXPLODE || k == ANIM_BIGIMPACTEXPLODE
			 || k == ANIM_FUELBARRELS || k == ANIM_FUELEXPLOSION || k == ANIM_TOTALDESTRUCTION || k == ANIM_BRIDGEDEATH
			 || k == ANIM_TRAINDEATH || k == ANIM_TANKDEATH) ? 2 : (k == ANIM_SMALLCOLLAPSE || k == ANIM_SMALLFIRE) ? 1 : 0);
	}
#endif

	switch ((int)animnum)
	{
		case ANIM_BIGEXPLOSION:
			if (WithinVisibleRange(hitCoords,400000))
			{
				_Miles.PlaySample((FileNum) (FIL_SFX_EXPLOSION_GROUND+Math_Lib.rnd(5)), (ItemBasePtr) itm);
				LaunchExplosion(hitpositm,worldptr);
				LaunchExplodePuff(hitpositm,1000,ExplodeSmokeShape,800,worldptr);
			}
			break;
		case ANIM_SMALLEXPLOSION:
		{
			if (WithinVisibleRange(hitCoords,400000))
			{
				ShapeNum	oldshape = hitpositm->shape;
				hitpositm->shape = shapehit;
				LaunchSparkDebris(hitpositm,worldptr);
				LaunchMiniExplosion(hitpositm,worldptr);
				hitpositm->World = grpCoords;
				LaunchScatteredFire(hitpositm,shapehit,worldptr);
				hitpositm->World = hitCoords;
				hitpositm->shape = oldshape;
			}
			else
			{
				Coords3D	firepos = grpCoords;
				firepos.Y += 8000 + Math_Lib.rnd(1000);

				Land_Scape.AddSmokeCloud(firepos,128/Timer_Code.FRAMETIME);
			}
			break;
		}
		case ANIM_GROUNDDEBRIS:
			if (WithinVisibleRange(hitCoords,200000))
				LaunchDirtyFingers(hitpositm,worldptr);
			break;
		case ANIM_SMALLDEBRIS:
		case ANIM_SMALLSPARK:
			if (WithinVisibleRange(hitCoords,50000))
				LaunchSpark(hitpositm,worldptr);
			break;
		case ANIM_GROUNDRICOCHET:
			if (	WithinVisibleRange(hitCoords,20000)
				||	(theShooter == Manual_Pilot.ControlledAC2)	)
				LaunchRicochetSmoke(hitpositm,RicochetSmokeShape,worldptr);
			break;
		case ANIM_WOODRICOCHET:
			if (	WithinVisibleRange(hitCoords,20000)
				||	(theShooter == Manual_Pilot.ControlledAC2)	)
				LaunchRicochetSmoke(hitpositm,WSMOKE,worldptr);
			break;
		case ANIM_SMALLFIRE:
			LaunchGuidedBurning(hitpositm,worldptr);
			_Miles.PlaySample(FIL_SFX_WOOD_BREAK1, (ItemBasePtr) hitpositm);
			break;
		case ANIM_BIGFIRE:
			if (WithinVisibleRange(hitCoords,400000))
				LaunchGroundExplosion(hitpositm,worldptr);
			break;
		case ANIM_ATEAM:
			LaunchDelayedExplosion((mobileitem*)itm,worldptr);
			break;
		case ANIM_BIGIMPACTNODIRT:
		case ANIM_SMALLIMPACTNODIRT:
		{
			if (WithinVisibleRange(hitCoords,400000))
			{
				UWord	oldshape = hitpositm->shape;

				hitpositm->shape = (ShapeNum) hitshape;

				_Miles.PlaySample((FileNum) (FIL_SFX_EXPLOSION_TANK+Math_Lib.rnd(3)), hitpositm);
				if (damagestrength > 26)
					LaunchFlash(hitpositm,0,worldptr);
				else
					LaunchSmallFlash(hitpositm,worldptr);

				hitpositm->World.X = grpCoords.X;
				hitpositm->World.Z = grpCoords.Z;

				LaunchMushroomCloud(hitpositm,damagestrength,worldptr);

				hitpositm->shape = (ShapeNum) oldshape;
			}
		}
		break;
		case ANIM_SMALLIMPACTEXPLODE:	
		{
			if (WithinVisibleRange(hitCoords,400000))
			{
				SLong	glevel = grpCoords.Y;
				UWord	oldshape = hitpositm->shape;
				ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(shapehit);

				hitpositm->shape = (ShapeNum) hitshape;
				_Miles.PlaySample((FileNum) (FIL_SFX_EXPLOSION_TANK+Math_Lib.rnd(3)), hitpositm);
				if (damagestrength > 26)
					LaunchFlash(hitpositm,0,worldptr);
				else
					LaunchSmallFlash(hitpositm,worldptr);

				hitpositm->World.X = grpCoords.X;
				hitpositm->World.Z = grpCoords.Z;
				LaunchDebris(hitpositm,DebrisDirtShape,2,(damagestrength * sdptr->Size)/100,worldptr);
				LaunchMushroomCloud(hitpositm,damagestrength,worldptr);
				LaunchExplosion(hitpositm,worldptr);
				hitpositm->shape = (ShapeNum) oldshape;
				grounddist = hitpositm->World.Y - glevel;
				if (grounddist < 300)
				{
					hitpositm->World.Y = glevel;
					LaunchShockwave(hitpositm,worldptr);
				}
			}
		}
		break;
		case ANIM_DEFAULT:
		case ANIM_SMALLCOLLAPSE:
		{
			if (WithinVisibleRange(hitCoords,160000))
			{
				hitpositm->World.Y = grpCoords.Y;
				LaunchDustRing(hitpositm,worldptr);
				LaunchGuidedFire(hitpositm,worldptr);
			}
			else
			{
				Coords3D	firepos = grpCoords;
				firepos.Y += 8000 + Math_Lib.rnd(1000);

				Land_Scape.AddSmokeCloud(firepos,128/Timer_Code.FRAMETIME);
			}
		}
		break;
		case ANIM_BIGIMPACTEXPLODE:
		{
			if (WithinVisibleRange(hitCoords,320000))
			{
				SLong	glevel = grpCoords.Y;

				_Miles.PlaySample((FileNum) (FIL_SFX_EXPLOSION_TANK+Math_Lib.rnd(3)), hitpositm);
				LaunchFlash(hitpositm,0,worldptr);
				LaunchExplosion(hitpositm,worldptr);
				LaunchDebris(hitpositm,DebrisDirtShape,2,16,worldptr);

				UWord	oldshape = hitpositm->shape;
				hitpositm->shape = shapehit;
				LaunchMushroomCloud(hitpositm,damagestrength,worldptr);
				hitpositm->shape = (ShapeNum)oldshape;

				grounddist = hitpositm->World.Y - glevel;
				if (grounddist < 300)
				{
					LaunchDirtyBuildingFingers(hitpositm,Math_Lib.rnd(),worldptr);

					hitpositm->World.Y = glevel;
					LaunchShockwave(hitpositm,worldptr);
				}
			}
		}
		break;
		case ANIM_BIGCOLLAPSE:
		{
			if (WithinVisibleRange(hitCoords,400000))
			{
				hitpositm->World.Y = grpCoords.Y;
				_Miles.PlaySample(FileNum(FIL_SFX_COLLAPSE_BUILDING_LARGE1+Math_Lib.rnd(4)),hitpositm);
				LaunchDustRing(hitpositm,worldptr);	
				LaunchSmoulder(hitpositm,worldptr);
			}
			else
			{
				Coords3D	firepos = grpCoords;
				firepos.Y += 8000 + Math_Lib.rnd(1000);

				Land_Scape.AddSmokeCloud(firepos,250/Timer_Code.FRAMETIME);
			}
		}
		break;											
		case ANIM_AMMOBOXES:										
			LaunchIgniteAmmoBoxes(hitpositm,groupindex,worldptr);
			break;											
		case ANIM_THROWBOXES:										
			LaunchAmmoBoxes(hitpositm,groupindex,hitterCoords,damagestrength,worldptr);
			break;
		case ANIM_FUELBARRELS:									
			LaunchGroundExplosion(hitpositm,worldptr);		
			LaunchFuelBarrels(hitpositm,worldptr);			
			break;											
		case ANIM_CHICKENS:
			if (WithinVisibleRange(hitCoords,100000))
			{
				_Miles.PlayOnce(FIL_SFX_HEN_SCUFFLE, (ItemBasePtr) hitpositm);
				LaunchBirds(hitpositm,hitCoords,ChickenShape,8,worldptr);
			}
			break;
		case ANIM_TANKDEATH:
			if (WithinVisibleRange(hitCoords,400000))
			{
				if (hitpositm->shape == BOMB)
				{
					_Miles.PlaySample((FileNum) (FIL_SFX_EXPLOSION_DISTANT1+Math_Lib.rnd(2)), (ItemBasePtr) hitpositm);
					LaunchSmoulder(hitpositm,worldptr);
					_Miles.StopSample(FIL_SFX_TANK_LOOP1,itm);
				}
			}
			break;											
		case ANIM_BRIDGEDEATH:									
			hitpositm->World = oldcoords;
			LaunchBridgeElement(itm,grpCoords,groupindex,worldptr);
			break;
		case ANIM_TRAINDEATH:									
			_Miles.PlaySample((FileNum) (FIL_SFX_EXPLOSION_DISTANT1+Math_Lib.rnd(2)), (ItemBasePtr) hitpositm);
			LaunchSmoulder(hitpositm,worldptr,TRUE);			
			break;
		case ANIM_FUELDAMAGE:
		{
			if (WithinVisibleRange(hitCoords,400000))
				LaunchSnapFlash(hitpositm,worldptr);

			SLong	fxlevel;
			if (weapptr)
			{
				WeapAnimData*	weapon = (WeapAnimData*) weapptr;
				if ((weapon->LauncherType==LT_FUEL) || (weapon->LauncherType==LT_INTFUEL))
					weapon->pitch = -1;
				else
					weapon->pitch = 32767;

				fxlevel = SHAPE.LogFuelDamage(itm,weapptr);
				if (fxlevel)
				{
					if (fxlevel > 15)
						LaunchVapourStream(weapptr,shapehit);
					else
					{
						hitpositm->World = oldcoords;
						KillLauncher(hitpositm,theShooter,worldptr,groupindex,&hitCoords);
					}
				}
			}
			else
			{
				fxlevel = SHAPE.LogFuelDamage(itm,NULL,randval);
				if (fxlevel)
				{
					if (fxlevel > 15)
						LaunchAircraftFire(hitpositm,hitCoords,worldptr);
					else
					{
						hitpositm->World = oldcoords;
						KillLauncher(hitpositm,theShooter,worldptr,groupindex,&hitCoords);
					}
				}
			}
		}
		break;
		case ANIM_WEAPONDAMAGE:									
			break;
		case ANIM_TURBULANCE:
			if (!_Replay.Playback)
			{
				if (itm->Status.size == AirStrucSize)
				{
					AirStrucPtr	ac = (AirStrucPtr) itm;
					ac->fly.pModel->SetLocalGust(oldcoords,hitCoords,damagestrength*10);
				}
				else
				{

				}
			}
			break;
		case ANIM_DROPGEAR:
			SHAPE.KillGear(itm);
			break;
		case ANIM_TOTALDESTRUCTION:
		{
			if (hitpositm == Manual_Pilot.ControlledAC2)
				Squad_Diary.UpdatePlayerLog(EFS_KIA);

			hitpositm->World = oldcoords;
			KillLauncher(hitpositm,theShooter,worldptr,groupindex,&hitCoords);
			break;
		}
		case ANIM_NAPALM:
			if (WithinVisibleRange(hitCoords,400000))
			{
				LaunchScatteredFire(hitpositm,shapehit,worldptr);
			}
			break;
		case ANIM_BLOKESEXPLODE:
		{
			if (WithinVisibleRange(hitCoords,100000))
			{
				UWord	maxtroops = randval;

				_Miles.PlayOnce((FileNum) (FIL_SFX_YELP1 + Math_Lib.rnd(5)),hitpositm);
				LaunchDebris(hitpositm,BlokeFlyingShape,0,maxtroops,worldptr,TRUE);
			}
			break;
		}
		case ANIM_BLOKESNAPALM:
		{
			if (WithinVisibleRange(hitCoords,200000))
			{
				UWord	maxtroops = randval;

				hitpositm->World = oldcoords;
				_Miles.PlayOnce((FileNum) (FIL_SFX_YELP1 + Math_Lib.rnd(5)),hitpositm);
				LaunchTroops(hitpositm,BlokeFireShape,hitCoords,worldptr,maxtroops);
			}
		}
		break;
		case ANIM_BLOKES:
		{
			if (WithinVisibleRange(hitCoords,200000))
			{
				UWord	maxtroops = randval;

				hitpositm->World = oldcoords;
				LaunchTroops(hitpositm,BlokeRunShape,hitCoords,worldptr,maxtroops);
			}
		}
		break;
		case ANIM_TOSS:
		{
			if (groupindex == -1)
				hitpositm->World = grpCoords;

			LaunchTossedShape(hitpositm,groupindex,hitterCoords,damagestrength,worldptr);
			break;
		}
		case ANIM_DEBRISDIRT:
		{
			if (WithinVisibleRange(hitCoords,100000))
			{
				ShapeDescPtr		sdptr = SHAPESTUFF.GetShapePtr(shapehit);
				ULong				size = 4 + ((sdptr->Size << 4) * damagestrength)/6324;

				LaunchDebris(hitpositm,DebrisDirtShape,2,size,worldptr);
			}
		}
		break;
		case ANIM_DEBRISMECH:
		{
			if (WithinVisibleRange(hitCoords,100000))
			{
				ShapeDescPtr		sdptr = SHAPESTUFF.GetShapePtr(shapehit);
				ULong				size = 4 + ((sdptr->Size << 4)*damagestrength)/6324;

				LaunchDebris(hitpositm,DebrisMechShape,0,size,worldptr);
			}
		}
		break;
		case ANIM_DEBRISWOOD:
		{
			if (WithinVisibleRange(hitCoords,100000))
			{
				ShapeDescPtr		sdptr = SHAPESTUFF.GetShapePtr(shapehit);
				ULong				size = 4 + ((sdptr->Size << 4)*damagestrength)/6324;
		
				LaunchDebris(hitpositm,DebrisWoodShape,2,size,worldptr);
			}
		}
		break;
		case ANIM_DEBRISBRICK:
		{
			if (WithinVisibleRange(hitCoords,100000))
			{
				ShapeDescPtr		sdptr = SHAPESTUFF.GetShapePtr(shapehit);
				ULong				size = 4 + ((sdptr->Size << 4)*damagestrength)/6324;

				LaunchDebris(hitpositm,DebrisBrickShape,2,size,worldptr);
				LaunchDirtyBuildingFingers(hitpositm,Math_Lib.rnd(),worldptr);
			}
		}
		break;
		case ANIM_TIMEBOMB:
		{
			AircraftAnimData*	adptr = (AircraftAnimData*) hitpositm->Anim;

			ULong	animoffset = uintptr_t(&adptr->ENGINELEFT) - uintptr_t(adptr);

			LaunchTimeBomb(hitpositm,animoffset,worldptr);
		}
		break;
		case ANIM_DUSTCLOUD:
			if (WithinVisibleRange(hitCoords,100000))
			{
				ShapeNum	oldshape = hitpositm->shape;
				hitpositm->shape = shapehit;

				LaunchMushroomCloud(hitpositm,damagestrength,worldptr);

				hitpositm->shape = oldshape;
			}
			break;
		case ANIM_TUMBLE:									
		{
			hitpositm->World = oldcoords;
			LaunchCollapse(itm,grpCoords,groupindex,worldptr);
		}
		break;
		case ANIM_SMALLFLASH:
			if (WithinVisibleRange(hitCoords,400000))
				LaunchSnapFlash(hitpositm,worldptr);
			break;
		case ANIM_SINK:
			hitpositm->World = oldcoords;
			LaunchBoatSink(itm,grpCoords,groupindex,worldptr);
			break;
		case ANIM_FUELEXPLOSION:
			if (WithinVisibleRange(hitCoords,200000))
			{
				hitpositm->World = grpCoords;
				LaunchFingers(hitpositm,worldptr);
				LaunchTransientTrail(hitpositm,FireballShape,500,FALSE,worldptr,400);
				LaunchExplodePuff(hitpositm,1000,ExplodeSmokeShape,800,worldptr);
			}
			break;
		case ANIM_SAGTRANSIENT:
			if (	(hitpositm->Status.size != TRANSIENTSIZE)
				&&	(hitpositm != Persons2::PlayerSeenAC)		)
				LaunchSAGTransient(hitpositm,shapehit,grpCoords,groupindex,worldptr);
			break;
		case ANIM_BURSTBALLOON:
		{
			ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(shapehit);
			ShapeNum		deadShape = (ShapeNum)sdptr->Type.shapenumber;
			animptr			adptr = itm->Anim;
			Coords3D		pos;
			MinAnimData*	mad;
			ShapeNum		testshape = itm->shape;

			SHAPE.SimpleGroupItemAnim(adptr,testshape,groupindex,pos);

			mad = (MinAnimData*)adptr;
			mad->IsInvisible = 1;
			mad->itemstate = DEAD;

			LaunchDeadBalloon(deadShape,grpCoords,worldptr);
			break;
		}
		case ANIM_SPAZGEAR:
		{
			if (itm->Status.size == AIRSTRUCSIZE)
			{
				AirStrucPtr	ac = (AirStrucPtr)itm;
				ac->fly.pModel->DamageGear(hitCoords);
			}
			break;
		}
		case ANIM_ACRICOCHET:
		{
			LaunchACRicochet(hitpositm,worldptr);
			break;
		}
		case ANIM_ENGINESMOKE:
		{
			if (itm == Persons2::PlayerSeenAC)
				Land_Scape.smokePlaneOn=true;
			break;
		}
		case ANIM_SCAREDBIRDS:
		{
			BirdCentralControl(hitpositm,ShapeNum(hitshape),groupindex,worldptr);
			break;
		}
		case ANIM_BLOKESHOT:
		{
			Anim_Control.SetPlayerAnim(hitpositm,ANIMATION_SHOT);
			break;
		}
		case ANIM_BLOKEDEAD:
		{
			_Miles.PlayOnce(FileNum(FIL_SFX_YELP1 + Math_Lib.rnd(5)),hitpositm);

			TransientItemPtr	newitem;
			newitem = SimplifiedSpriteLaunch(hitpositm,ShapeNum(hitshape),2000,MOBILE_DEBRIS);
			if (newitem)
			{
				SWord	newhdg;
				SLong	vel;

				ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(ShapeNum(hitshape));
				if (sdptr->AnimDataSize == TROOPANIM)
				{
					TroopAnimData*	adptr = (TroopAnimData*)newitem->Anim;
					if (hitpositm->OverFrance())
						adptr->stripno = CLOTHING_LWPILOT;
					else
						adptr->stripno = CLOTHING_RAFPILOT;
				}

				if (theShooter->Status.size >= MOBILESIZE)
					newhdg = Math_Lib.arctan(MobileItemPtr(theShooter)->vel_x,MobileItemPtr(theShooter)->vel_z);
				else
					newhdg = Math_Lib.rnd();

				Anim_Control.SetPlayerAnim(newitem,ANIMATION_AARGH);

				vel = Math_Lib.rnd(100);

				newitem->World = oldcoords;
				newitem->hdg = Angles(newhdg);			
				newitem->pitch = ANGLES_30Deg;
 				newitem->vel_ = (100 + vel)*1000;
				newitem->CalcVels();

				AddTransientItemToWorld(newitem,worldptr);
			}

			hitpositm->Status.deadtime = 1;
			MinAnimData*	mad = (MinAnimData*)hitpositm->Anim;
			mad->itemstate = DEAD;
			mad->IsInvisible = 1;
			break;
		}
		case ANIM_COMEDYBALLOON:
		{
			break;
		}
	}

	hitpositm->World = oldcoords;
}

void TransObj::LaunchSmokeCloud(mobileitem *launcher,ShapeNum	theShape,COORDS3D	pos,WorldStuff &worldptr)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(launcher,theShape,6000,MOBILE_STATIONARY);
	if (newitem)
	{
		newitem->World = pos;
		newitem->TransRandom = 0;

		AddTransientItemToWorld(newitem,worldptr);
	}
}

void	TransObj::LaunchDirtSmall(mobileitem* launcher,WorldStuff& worldptr, bool dosound)
{
	TransientItem*	newitem = SimplifiedSpriteLaunch(launcher,BULGND,170,MOBILE_STATIONARY);
	if (newitem)
	{
		if (dosound)
			_Miles.PlaySample((FileNum)(FIL_SFX_RICOCHET_SOFT_SURFACE1+Math_Lib.rnd(2)),newitem);

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::LaunchDirtMedium(mobileitem* launcher,WorldStuff& worldptr)
{
	if (	(desiredFPS <= realFPS)
		&&	WithinVisibleRange(launcher->World,400000)	)
	{
		TransientItem*	newitem;
		newitem = SimplifiedSpriteLaunch(launcher,DRTYX,400,MOBILE_STATIONARY);
		if (newitem)
			AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::LaunchDirtLarge(mobileitem* launcher,WorldStuff& worldptr)
{
	if (WithinVisibleRange(launcher->World,400000))
	{
		TransientItemPtr	newitem;
		ANGLES				hdg,pitch,roll;
		hdg=launcher->hdg;
		Three_Dee.pMigLand->GetShadowAngles(launcher->World,hdg,pitch,roll);
		newitem = SimplifiedSpriteLaunch(launcher,DRTYX,400,MOBILE_STATIONARY);
		if (newitem)
			AddTransientItemToWorld(newitem, worldptr);
		newitem = SimplifiedSpriteLaunch(	launcher,
											ExplosionShockShape,
											100,MOBILE_STATIONARY);
		if (newitem)
		{
			newitem->World.Y += METRES01;
			newitem->hdg = hdg;
			newitem->pitch = pitch;
			newitem->roll = roll;
			AddTransientItemToWorld(newitem, worldptr);
		}
	}
}

void	TransObj::LaunchSplashSmall(mobileitem* launcher,WorldStuff& worldptr)
{
	TransientItem*	newitem = SimplifiedSpriteLaunch(launcher,BULWAT,200,MOBILE_STATIONARY);
	if (newitem)
	{
		_Miles.PlaySample(FIL_SFX_RICOCHET_WATER1,newitem);
		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::LaunchSplashMedium(mobileitem* launcher,WorldStuff& worldptr)
{
	if (WithinVisibleRange(launcher->World,300000))
	{
		TransientItem*	newitem = SimplifiedSpriteLaunch(launcher,SPLASH,700,MOBILE_STATIONARY);
		if (newitem)
			AddTransientItemToWorld(newitem, worldptr);

		_Miles.PlayOnce(FIL_SFX_COLLISION_WATER,launcher);
	}
}

void	TransObj::LaunchSplashLarge(mobileitem* launcher,WorldStuff& worldptr)
{
	if (WithinVisibleRange(launcher->World,300000))
	{
		TransientItem*	newitem;

		newitem = SimplifiedSpriteLaunch(launcher,GNDEXP,400,MOBILE_STATIONARY);
		if (newitem)
			AddTransientItemToWorld(newitem, worldptr);

		_Miles.PlayOnce(FIL_SFX_COLLISION_WATER,launcher);
	}
}

void	TransObj::LaunchDustRingBig(mobileitem* launcher,WorldStuff& worldptr)
{
	if (WithinVisibleRange(launcher->World,200000))
	{
		TransientItem*	newitem;

		newitem = SimplifiedSpriteLaunch(	launcher,
											DRTSHK,
											400,MOBILE_STATIONARY);

		if (newitem)
		{
			_Miles.PlaySample(FileNum(FIL_SFX_DEBRIS_SHOWER1+Math_Lib.rnd(4)),newitem);
			AddTransientItemToWorld(newitem, worldptr);
		}
	}
}

void	TransObj::DoImpactGround(ItemPtr	launcher, Coords3D	impactpos,UByte	areatype)
{
	WorldStuff	*world = mobileitem::currworld;
	UWord		HitStrength = SHAPESTUFF.GetShapeDamageStrength(launcher->shape);
	UWord		HitDamageType = SHAPESTUFF.GetShapeDamageType(launcher->shape);
	AreaType	theArea = (AreaType)areatype;
	Coords3D	oldpos = launcher->World;

	launcher->World = impactpos;
#if defined(BOB_LINUX)
	bob_bombsmoke_event(impactpos.X, impactpos.Y, impactpos.Z,
		(HitDamageType != DMT_BULLET && theArea != AT_sea && theArea != AT_stream) ? 2 : 0);
#endif

	SLandLight lightDef;
	lightDef.pos=impactpos;
	lightDef.color.r=0xFF00;
	lightDef.color.g=0xFF00;
	lightDef.color.b=0xFF00;
	lightDef.timer=50;
	lightDef.range=25000;

	switch (HitDamageType)
	{
	case DMT_BULLET:
	{
		if (WithinVisibleRange(impactpos,160000))
		{
			switch (theArea)
			{
			case AT_sea:
			case AT_stream:
				LaunchSplashSmall((mobileitem*)launcher,*world);
				break;
			case AT_village:
			case AT_denseTown:
			case AT_sparseTown:
			case AT_denseCity:
			case AT_sparseCity:
			case AT_cityBase:
			case AT_urbanBuildup:
			case AT_whiteChalk:
				LaunchDirtSpark((mobileitem*)launcher,*world);
				break;
			default:
				LaunchDirtSmall((mobileitem*)launcher,*world);
				break;
			}
		}
	}
	break;
	case DMT_FIRE:
	{
		if (	View_Object
			&&	(launcher->Status.size == TRANSIENTSIZE)
			&&	(((TransientItemPtr)launcher)->Launcher == Manual_Pilot.ControlledAC2))
			View_Object->PossDirectorAction(launcher->World);

		if ( IsWater( theArea ) )
		{
			_Miles.PlayOnce(FIL_SFX_DEBRIS_WATER2,launcher);
			LaunchSplashMedium((mobileitem*)launcher,*world);
		} else 
			LaunchNapalmStrike((mobileitem* )launcher,*world);
	}
	break;
	case DMT_EXPLOSION:
	{
		if (	View_Object
			&&	(launcher->Status.size == TRANSIENTSIZE)
			&&	(((TransientItemPtr)launcher)->Launcher == Manual_Pilot.ControlledAC2))
			View_Object->PossDirectorAction(launcher->World);

		LaunchShockwave((mobileitem*)launcher,*world);
		LaunchRealShockwave((mobileitem*)launcher,HitStrength,*world);

		if (IsWater(theArea))
		{
			if (HitStrength > 24)
			{
				_Miles.PlayOnce(FIL_SFX_COLLISION_WATER,launcher);
				LaunchSplashLarge((mobileitem*)launcher,*world);
			}
			else
			{
				_Miles.PlayOnce(FIL_SFX_DEBRIS_WATER2,launcher);
				LaunchSplashMedium((mobileitem*)launcher,*world);
			}
		}
		else
		{
			LaunchExplodePuff((mobileitem*)launcher,1000,ExplodeDirtShape,800,*world);

			Land_Scape.LogCrater(launcher->World,HitStrength);

			LaunchFlash((mobileitem*)launcher,HitStrength,*world);

			_Miles.PlaySample((FileNum) (FIL_SFX_EXPLOSION_TANK+Math_Lib.rnd(3)), launcher);

			LaunchDirtMedium((mobileitem*)launcher,*world);

			LaunchCrater((mobileitem*)launcher,*world);
		}
	}

	break;
	default:
	{
		if ( IsWater( theArea ) )
			LaunchSplashMedium((mobileitem*)launcher,*world);
		else
		{
			ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(launcher->shape);
			SLong			impactsize = sdptr->Size << 4;

			if (launcher->Status.size == TRANSIENTSIZE)
			{
				TransientItem*	mobptr = (TransientItem*) launcher;
				SLong		vel = mobptr->vel_y;

				if (vel < 0) vel = -vel;

				impactsize *= vel;
				impactsize /= 10000;
			}

			if (impactsize < 100)
				LaunchDustRing((mobileitem*)launcher,*world);
			else
			{

				LaunchDustRingBig((mobileitem*)launcher,*world);
			}
		}
	}
	break;
	}

	launcher->World = oldpos;
}

void	TransObj::LandedEffect(AirStrucPtr	ac, SLong	landed,Bool send,bool fromPacket)
{
#ifdef	_CACHE_CHECK_
	File_Man.DebugLog("HIT!");
#endif

	if(ac->fly.numinsag)
	{
		LaunchDirtLarge(ac, *mobileitem::currworld);
		ac->DestroySag();
		ac->Status.deadtime = 1;
		return;
	}

	if((_Analogue.FF_airframe) && (ac == Persons2::PlayerSeenAC))
		switch(landed)
		{
			case _Collide.NOSE_TOUCH:		_Analogue.FFstiff.SetX(30000,  30000);	break;
			case _Collide.TAIL_TOUCH:		_Analogue.FFstiff.SetX(30000, -30000);	break;
			case _Collide.LEFT_WING_TOUCH:	_Analogue.FFstiff.SetZ(30000,  30000);	break;
			case _Collide.RIGHT_WING_TOUCH:	_Analogue.FFstiff.SetZ(30000, -30000);	break;
		}

	UByte		theArea;
	WorldStuff	*world = mobileitem::currworld;
	SLong		gheight = GetGroundLevel(ac,theArea);
	ULong		oldmovecode;
	Bool		onWater = FALSE;
	Bool		onSparky = FALSE;
	Bool		doEffect = TRUE;
	Bool		doSpecial = Bool(!ac->IsHealthyMovecode(oldmovecode));
	Bool		haddamage,isPlayer;
	if (ac->lasthitter.count)
		haddamage = TRUE;
	else
		haddamage = FALSE;

	HitTheDeck = true;

	ac->fly.rpm /= 2;
	ac->fly.rpm1 /= 2;			

	if (!fromPacket)
	{
		if (	(ac==Persons2::PlayerSeenAC)
			||	(ac==Persons2::PlayerGhostAC)	)
		{
			isPlayer = TRUE;
			if (Manual_Pilot.controlmode==ManualPilot::PILOTDEAD)
				doSpecial = TRUE;

			if (!Save_Data.gamedifficulty[GD_GROUNDCOLLISIONS])
			{
				ac->World.Y = gheight;
				doEffect = FALSE;
				if (!doSpecial)
				{
					AircraftAnimData*	adptr = (AircraftAnimData*) ac->Anim;

					if (	(!adptr->acleglowerl && !adptr->LEFTWHEEL)
						&&	(!adptr->acleglowerr && !adptr->RIGHTWHEEL)	)
						ac->World.Y -= ac->fly.pModel->GearList->pos0.y;
					else
						ac->World.Y += ac->classtype->deckshunt;
					ac->pitch = ac->classtype->deckangle;
					ac->roll = ANGLES_0Deg;
					ac->fly.pModel->UpdateModel(ac);

				}
			}
		}
		else
			isPlayer = FALSE;
	}
	else
	{
		isPlayer = FALSE;
		send = FALSE;
	}

	if (!doSpecial && !doEffect)
		return;

	if (_DPlay.Implemented || _Replay.Record)
	{
		UByte b1,b2;

		b1=(((UWord)landed)>>8)&255;
		b2=((UWord)landed)&255;

		if (send
			&& ac==Persons2::PlayerSeenAC)
			_DPlay.NewSpecial(DPlay::PIDC_LANDEDEFFECT,b1,b2,theArea);
	}

	switch (theArea)
	{
		case AT_sea:
		case AT_stream:
			onWater = TRUE;
			break;
		case AT_village:
		case AT_denseTown:
		case AT_sparseTown:
		case AT_denseCity:
		case AT_sparseCity:
		case AT_cityBase:
		case AT_urbanBuildup:
		case AT_whiteChalk:
			onSparky = TRUE;
			break;
	}

	if (!doSpecial)
	{
		Squad_Diary.SetAC(ac,ac->Anim);

		AircraftAnimData	*adptr = (AircraftAnimData*) ac->Anim;
		if (IsWater(theArea))
		{
			adptr->hasdust = TRUE;

			_Miles.PlayOnce(FIL_SFX_COLLISION_WATER,ac);

			switch (landed)
			{
				case _Collide.PROP_TOUCH:
				{
					Manual_Pilot.DeathSequenceOverride(ac,AUTO_HITWATER);
					LaunchWaterTrail(ac,*world);

					SHAPE.ForceDamage(ac, ac, &adptr->ENGINELEFT, BitStates(254));
					SHAPE.ForceDamage(ac, ac, &adptr->ENGINERIGHT, BitStates(254));

					if (isPlayer)
					{
						View_Object->SetToDeathView(DEATH_SKID);
						Squad_Diary.UpdatePlayerLog(EFS_BadCrashField);
					}
					break;
				}
				case _Collide.NOSE_TOUCH:
				{
					Manual_Pilot.DeathSequenceOverride(ac, AUTO_CRASHTUMBLE);
					KillLauncher(ac,ac,*world);
					if (isPlayer)
					{
						View_Object->SetToDeathView(DEATH_SKID);
						Squad_Diary.UpdatePlayerLog(EFS_ACLOST);
					}

					if (!fromPacket)
						ac->vel_ = ac->vel_x = ac->vel_y = ac->vel_z = 0;
					break;
				}
				case _Collide.RIGHT_WING_TOUCH:
				{
					Manual_Pilot.DeathSequenceOverride(ac, AUTO_CRASHTUMBLE);
					SHAPE.ForceDamage(ac,ac,&adptr->RIGHTWINGIN,BS_DEAD);
					LaunchWaterTrail(ac,*world);
					if (isPlayer)
					{
						View_Object->SetToDeathView(DEATH_SKID);
						Squad_Diary.UpdatePlayerLog(EFS_BadCrashField);
					}
					break;
				}
				case _Collide.LEFT_WING_TOUCH:
				{
					Manual_Pilot.DeathSequenceOverride(ac, AUTO_CRASHTUMBLE);
					SHAPE.ForceDamage(ac,ac,&adptr->LEFTWINGIN,BS_DEAD);
					LaunchWaterTrail(ac,*world);
					if (isPlayer)
					{
						View_Object->SetToDeathView(DEATH_SKID);
						Squad_Diary.UpdatePlayerLog(EFS_BadCrashField);
					}
					break;
				}
				default:
				{
					Manual_Pilot.DeathSequenceOverride(ac, AUTO_HITWATER);
					LaunchWaterTrail(ac,*world);
					if (isPlayer)
					{
						if (haddamage)
							Squad_Diary.UpdatePlayerLog(EFS_BadCrashField);
						else
							Squad_Diary.UpdatePlayerLog(EFS_DitchedField);

						View_Object->SetToDeathView(DEATH_SKID);
					}
					break;
				}
			}

			LaunchSplashMedium(ac,*world);
		}
		else
		{
			if (landed == _Collide.LANDED_OK)
			{
			}
			else
			{
				LaunchExplodePuff(ac,500,DRTSML,450,*world);
				if(ac->vel_y < - ac->classtype->landingspeed / 2)
				{
					Manual_Pilot.DeathSequenceOverride(ac, AUTO_NOPPILOT);
					if (!fromPacket)
					{
						UByte	theArea;
						ac->World.Y = GetGroundLevel(ac,theArea);
						ac->vel_ = ac->vel_x = ac->vel_y = ac->vel_z = 0;
					}

					ExplodeAC(ac,ac,*world);
					LaunchMushroomCloud(ac, 10, *world);
				}
				else if (ac->vel_ > 1000000)
				{
					_Miles.PlayOnce(FIL_SFX_COLLISION_GROUND3,ac);
					LaunchFakeDelayedExplosion(ac,*world);
					LaunchTransientTrail(ac,DRTSML,300,FALSE,*world,200);

					Manual_Pilot.DeathSequenceOverride(ac, AUTO_CRASHTUMBLE);

					if (isPlayer)
					{
						Squad_Diary.UpdatePlayerLog(EFS_PILOTLOST);

 						View_Object->SetToDeathView(DEATH_TUMBLE);
					}
				}
				else
				switch (landed)
				{
					case _Collide.PROP_TOUCH:
					{
						if(((adptr->aclegsuspl != 0) || (adptr->aclegsuspr != 0)) && (ac->vel_ < ac->classtype->landingspeed / 2))
						{

							Manual_Pilot.DeathSequenceOverride(ac, AUTO_CRASHNOSE);

							Squad_Diary.SetACState(DAMMAGED);

							if (isPlayer)
							{
								Squad_Diary.UpdatePlayerLog(EFS_DitchedField);

 								View_Object->SetToDeathView(DEATH_SKID);
							}
						}
						else if(adptr->acrpm < 1000)
						{
 							SHAPE.ForceDamage(ac, ac, &adptr->FRONT, BitStates(254));
						}
						else if(ac->vel_ < ac->classtype->landingspeed)
						{
							Manual_Pilot.DeathSequenceOverride(ac,AUTO_CRASHFLIP);

							Squad_Diary.SetACState(DAMMAGED);

							LaunchExplodePuff(ac,500,DRTSML,450,*world);
 							if (isPlayer)
							{
								Squad_Diary.UpdatePlayerLog(EFS_DitchedField);

 								View_Object->SetToDeathView(DEATH_SKID);
							}
						}
						else
						{

							Manual_Pilot.DeathSequenceOverride(ac, AUTO_CRASHTUMBLE);
							LaunchDirtLarge(ac, *world);

 							if (isPlayer)
							{
								Squad_Diary.UpdatePlayerLog(EFS_BadCrashField);

 								View_Object->SetToDeathView(DEATH_TUMBLE);
							}

						}
						break;
					}

					case _Collide.NOSE_TOUCH:
					case _Collide.RIGHT_WING_TOUCH:
					case _Collide.LEFT_WING_TOUCH:
					{

						Manual_Pilot.DeathSequenceOverride(ac, AUTO_CRASHTUMBLE);
						LaunchDirtLarge(ac, *world);

						if (isPlayer)
						{
							Squad_Diary.UpdatePlayerLog(EFS_BadCrashField);

							View_Object->SetToDeathView(DEATH_TUMBLE);
						}
						break;
					}
					case _Collide.WHEEL_AND_WING_TOUCH:
					{
						if(ac->vel_ < ac->classtype->landingspeed)
						{

							Manual_Pilot.DeathSequenceOverride(ac, AUTO_CRASHONEWHEEL);

							Squad_Diary.SetACState(DAMMAGED);

							LaunchDustTrail2(ac, *world);
							if (isPlayer)
							{
								Squad_Diary.UpdatePlayerLog(EFS_DitchedField);
								View_Object->SetToDeathView(DEATH_TUMBLE);
							}
						}
						else
						{

							Manual_Pilot.DeathSequenceOverride(ac, AUTO_CRASHTUMBLE);
							LaunchDirtLarge(ac, *world);
							if (isPlayer)
							{
								Squad_Diary.UpdatePlayerLog(EFS_BadCrashField);
								View_Object->SetToDeathView(DEATH_TUMBLE);
							}
						}
						break;
					}
					case _Collide.LANDED_BELLY:
					{
						if(ac->vel_ * 10 < 12 * ac->classtype->landingspeed)
						{

							Manual_Pilot.DeathSequenceOverride(ac, AUTO_CRASHSKID);

							Squad_Diary.SetACState(DAMMAGED);

							LaunchDustTrail2(ac, *world);
							if (isPlayer)
							{
								Squad_Diary.UpdatePlayerLog(EFS_DitchedField);
								View_Object->SetToDeathView(DEATH_TUMBLE);
							}
						}
						else
						{

							Manual_Pilot.DeathSequenceOverride(ac, AUTO_CRASHTUMBLE);
							LaunchDirtLarge(ac, *world);
							if (isPlayer)
							{
								Squad_Diary.UpdatePlayerLog(EFS_BadCrashField);
								View_Object->SetToDeathView(DEATH_TUMBLE);
							}
						}
						break;
					}
					
					default:
					{
						if (ac->vel_ < MPH100)
						{
							_Miles.PlayOnce(FIL_SFX_COLLISION_GROUND4,ac);
							if (onSparky)
								LaunchTransientTrail(ac,SparkShape,4,TRUE,*world,65536,TRUE);
							else
							{
								adptr->hasdust = TRUE;
								LaunchDustTrail2(ac,*world);
							}

							if (isPlayer)
							{
								if (haddamage)
									Squad_Diary.UpdatePlayerLog(EFS_BadCrashField);
								else
									Squad_Diary.UpdatePlayerLog(EFS_DitchedField);

								View_Object->SetToDeathView(DEATH_SKID);
							}
						}
						else
						{
							if (isPlayer)
								Squad_Diary.UpdatePlayerLog(EFS_BadCrashField);

							_Miles.PlayOnce(FIL_SFX_COLLISION_GROUND3,ac);
							LaunchFakeDelayedExplosion(ac,*world);

							SHAPE.DetatchAllVapourStreams(ac);
							if (!onSparky)
							{
								adptr->hasdust = TRUE;
								LaunchDustTrail2(ac,*world);
							}

							LaunchTransientTrail(ac,SmallFireballShape,300,FALSE,*world,65536);
							LaunchCrater(ac,*world);
						}

						Manual_Pilot.DeathSequenceOverride(ac,AUTO_CRASHSKID);
						if (isPlayer)
							View_Object->SetToDeathView(DEATH_SKID);
						break;
					}
					break;
				}
			}
		}

		Squad_Diary.UpdateACDamage();
	}
	else
	{
		if (fromPacket)
		{
			if (_Replay.Playback)
			{
				if (onWater)
				{
					if (SHAPESTUFF.GetShapePtr(ac->shape)->AnimDataSize == AIRCRAFTANIM)
					{
						AircraftAnimData	*adptr = (AircraftAnimData*) ac->Anim;

						adptr->ENGINELEFT = BS_DEAD;	
						adptr->ENGINERIGHT = BS_DEAD;	
					}
					else
					{
						SimpleAircraftAnimData	*adptr = (SimpleAircraftAnimData*) ac->Anim;

						adptr->ENGINELEFT = BS_DEAD;
						adptr->ENGINERIGHT = BS_DEAD;
					}

					LaunchSplashMedium(ac,*world);
				}
				else
				{
					KillLauncher(ac,ac,*world);
					LaunchFire(ac,*world);
				}

				if (oldmovecode != 0xFFFFFFFF)
				{
					if (onWater)
						_Replay.ReplayDeathMode = RDEATH_SKID;
					else
						_Replay.ReplayDeathMode = RDEATH_NULL;
				}
			}
			else
			{
				if (oldmovecode != AUTO_NOPPILOT)
				{
					ac->pitch = ANGLES_0Deg;
					ac->roll = ANGLES_0Deg;

					if (onWater)
					{
						if (SHAPESTUFF.GetShapePtr(ac->shape)->AnimDataSize == AIRCRAFTANIM)
						{
							AircraftAnimData	*adptr = (AircraftAnimData*) ac->Anim;

							adptr->ENGINELEFT = BS_DEAD;	
							adptr->ENGINERIGHT = BS_DEAD;	
						}
						else
						{
							SimpleAircraftAnimData	*adptr = (SimpleAircraftAnimData*) ac->Anim;

							adptr->ENGINELEFT = BS_DEAD;
							adptr->ENGINERIGHT = BS_DEAD;
						}

						LaunchSplashMedium(ac,*world);
					}
					else
					{
						KillLauncher(ac,ac,*world);
						if (ac==Manual_Pilot.ControlledAC2)
							View_Object->SetToDeathView();

						LaunchDirtMedium(ac,*world);
					}

					if (oldmovecode != 0xFFFFFFFF)
					{
						ac->vel_ = 0;
						if (onWater)
							ac->movecode = AUTO_HITWATER;
						else
						{
							ac->movecode = AUTO_NOPPILOT;
						}
					}
				}
			}
 		}
		else
		{
			if (oldmovecode != AUTO_NOPPILOT)
			{
				ac->pitch = ANGLES_0Deg;
				ac->roll = ANGLES_0Deg;

				if (onWater)
				{
					if (SHAPESTUFF.GetShapePtr(ac->shape)->AnimDataSize == AIRCRAFTANIM)
					{
						AircraftAnimData	*adptr = (AircraftAnimData*) ac->Anim;

						adptr->ENGINELEFT = BS_DEAD;	
						adptr->ENGINERIGHT = BS_DEAD;	
					}
					else
					{
						SimpleAircraftAnimData	*adptr = (SimpleAircraftAnimData*) ac->Anim;

						adptr->ENGINELEFT = BS_DEAD;
						adptr->ENGINERIGHT = BS_DEAD;
					}

					LaunchSplashMedium(ac,*world);
				}
				else
				{
					MinAnimData*	mad = (MinAnimData*)ac->Anim;
					if (!mad->IsInvisible)
					{
						ExplodeAC(ac,ac,*world);
						LaunchFire(ac,*world);
					}
					else
						LaunchDustRingBig(ac,*world);

					Manual_Pilot.DeathSequenceOverride(ac,AUTO_NOPPILOT);
					if (isPlayer)
						View_Object->SetToDeathView();

					SHAPE.ResetAnimData_NewShape(ac,PDEATH,0,true);
					mad->itemstate = DEAD;
				}

				if (oldmovecode != 0xFFFFFFFF)
				{
					ac->vel_ = 0;
					if (onWater)
						ac->movecode = AUTO_HITWATER;
					else
					{
						ac->movecode = AUTO_NOPPILOT;
					}

				}
			}
		}
	}

	HitTheDeck = false;
	if (!fromPacket)
	{
		ac->vel_y = 0;
		if(		(ac->movecode != AUTO_CRASHSKID)
			&&	(ac->movecode != AUTO_CRASHROLL) 
			&&	(ac->movecode != AUTO_CRASHONEWHEEL) 
			&&	(ac->movecode != AUTO_CRASHNOSE) 
			&&	(ac->movecode != AUTO_CRASHFLIP) 
			&&	(ac->movecode != AUTO_CRASHTUMBLE) 
			&&	(ac->movecode != AUTO_HITWATER)		)
			ac->vel_ = ac->vel_x = ac->vel_y = ac->vel_z = 0;
	}

	ac->DoAllSAGChecks();
}

void	TransObj::LaunchBubbles(mobileitem* launcher,SLong	dist,WorldStuff& worldptr)
{
	if (WithinVisibleRange(launcher->World,200000))
	{
		if (Math_Lib.rnd() > 32000)
		{
			TransientItem*	newitem;
			SLong			rdist;
			ANGLES			theAngle = (Angles)Math_Lib.rnd();
			SLong			xdist, zdist;
			SWord			sin_ang, cos_ang;

			dist = (Math_Lib.rnd() * dist)>>16;

			Math_Lib.high_sin_cos(theAngle,sin_ang,cos_ang);

			xdist = (dist * cos_ang)/ANGLES_FRACT;
			zdist = (dist * sin_ang)/ANGLES_FRACT;

			newitem = SimplifiedSpriteLaunch(	launcher,
												SDUST,
												100,MOBILE_STATIONARY);

			if (newitem)
			{
				newitem->World.X += xdist;
				newitem->World.Z += zdist;
				newitem->World.Y = 0;

				AddTransientItemToWorld(newitem, worldptr);
			}

			_Miles.PlayOnce(FIL_SFX_BUBBLES,launcher);
		}
	}
}

void	TransObj::LaunchWaterTrail(	mobileitem* launcher,
									WorldStuff& worldptr	)
{
	TransientItem*	newitem = LaunchGuidedMissile(	launcher,
													(itemptr )launcher,
													WATSHP,
													LIFETIME_SMOKETRAIL,
													MOBILE_SMOKETRAIL);
	if (newitem)
	{
		MoveGunAnimData*	adptr = (MoveGunAnimData*)newitem->Anim;
		WeapAnimData*		weapon = (WeapAnimData*) &adptr->weaponlaunchers[0];

		SHAPE.InitTrailFields((UByteP)weapon,0,32000,LT_DUST);	

		LaunchVapourStream((UByteP)weapon,WATSHP);	

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::LaunchFingers(	mobileitem* launcher,
									WorldStuff& worldptr	)
{
	if (WithinVisibleRange(launcher->World,100000))
	{
		TransientItem*	newitem;
		MoveGunAnimData*	adptr;
		WeapAnimData*		weapon;
		UWord	newhdg;
		UWord	newpitch;
		Float	sin_ang, cos_ang;
		SLong	vel;
		SLong	velhori,vely;
		SLong	temp;
		SLong	count,maxfingers;
		SWord	pitchover;

		if (desiredFPS > realFPS)
			maxfingers = 2;
		else
			maxfingers = 5;


		for (count = 0; count < maxfingers; count++)
		{
			newitem = SimplifiedSpriteLaunch(launcher,			
											FIREB,	
											700,MOBILE_DEBRIS);
			if (newitem)
			{
				adptr = (MoveGunAnimData*)newitem->Anim;
				weapon = (WeapAnimData*) &adptr->weaponlaunchers[0];

				SHAPE.InitTrailFields((UByteP)weapon,0,32000,LT_FUEL);

				LaunchVapourStream((UByteP)weapon,FIREB);	

				newhdg = Math_Lib.rnd();
				newpitch = (Math_Lib.rnd()*13653) >> 16;
				vel = 150000 + (Math_Lib.rnd(250)*1000);

				Math_Lib.high_sin_cos((Angles)newpitch,sin_ang,cos_ang);

				Float	fvel,fvelx,fvely,fvelz,fvelh,ftemp;

				fvel = Float(vel);
				ftemp = fvel * sin_ang;	fvely = ftemp;
				ftemp = fvel * cos_ang; fvelh = ftemp;

				newitem->hdg = (Angles) newhdg;			
				newitem->vel_y = fvely;		
				
				Math_Lib.high_sin_cos((Angles)newhdg ,sin_ang, cos_ang);

				fvelx = fvelh * sin_ang;
				fvelz = fvelh * cos_ang;

				newitem->vel_x = fvelx;
				newitem->vel_z = fvelz;
				newitem->vel_ = fvel;

				newitem->roll = ANGLES_0Deg;
				newitem->pitch = (Angles) newpitch;

				pitchover = Math_Lib.rnd()>>8;
				newitem->TransRandom = pitchover;

				AddTransientItemToWorld(newitem,worldptr);
			}
		}
	}
}

void	TransObj::LaunchSmokePuff2(mobileitem*	launcher,
									const Coords3D&		posP,
									ShapeNum		theShape,
									UWord		deathShape,
									SLong		velhori,
									SLong		vely,
									SWord		hdg,
									SLong		lifetime,
									SLong		maxlife,
									WorldStuff&	worldptr)
{
	TransientItem*	newitem;
	newitem = SimplifiedSpriteLaunch(	launcher,
										theShape,
										lifetime,
										MOBILE_MOVSMK);
	
	if (newitem)
	{
		newitem->World = posP;
		newitem->World.Y += 200;
		Float sin_ang, cos_ang;
		Float	fvelh = Float(velhori);
		Math_Lib.high_sin_cos(Angles(hdg), sin_ang, cos_ang);
		newitem->vel_x = (fvelh * sin_ang);
		newitem->vel_z = (fvelh * cos_ang);
		newitem->vel_y = vely;
		newitem->hdg = (Angles) hdg;
		newitem->TransRandom = (maxlife * 6)>>3;
		newitem->roll = (Angles) UWord(lifetime);
		newitem->pitch = (Angles) deathShape;

		AddTransientItemToWorld(newitem, worldptr);
	}
}

SLong	TransObj::ActivateStation(AirStrucPtr	ac, UWord &ammotot, UWord	&muzdelay, WorldStuff& world)
{
	SLong	index = -1;												
	ULong	muzVel;
	SLong	weapon = ac->weap.weapontype;
	SWord	ammoGone,cannonGone;

	if ((weapon & LT_MASK) == LT_BULLET)
		ac->ACMAS().FrightenBogie();
	else
	{

		if ((weapon & LT_MASK) == LT_BOMB)
		{
			Bool unArmed;
			if (weapon == LT_NAPALM)
				unArmed = TRUE;
			else
				unArmed = FALSE;

			index = ReActivateStation(ac,muzVel,ammotot,muzdelay,ammoGone,cannonGone,world,unArmed);
			if (index > -1)												
			{															
				SLong	massGone = SHAPE.ReduceLauncherLoad(ac,index,ammoGone);
																		
				ac->SetWeaponForce(massGone,muzVel,muzdelay);			
			}
			else
				return -1;
		}
	}

	index = ReActivateStation(ac,muzVel,ammotot,muzdelay,ammoGone,cannonGone,world);
	if (index > -1)												
	{															
 		SLong	massGone = SHAPE.ReduceLauncherLoad(ac,index,ammoGone);
 
 		ac->SetWeaponForce(massGone,muzVel,muzdelay);
		if (ac == Persons2::PlayerSeenAC)
		{
			PolyPitAnimData*	padptr = (PolyPitAnimData*)ac->Anim;
			padptr->prevammo[index] -= ammoGone;

			if ((weapon&LT_MASK)!=LT_BOMB)
			{
 				padptr->actotalammoleft -= ammoGone;
				padptr->accannonammoleft -= cannonGone;
			}
		}
	}				
	
	return(index);
}

void	TransObj::DummyLandedEffect(AirStrucPtr	ac, SLong	landed,UByte atype)
{
	LandedEffect(ac,landed,FALSE,true);

}

void	TransObj::LaunchBridgeElement(	ItemPtr	launcher,
										Coords3D& noncorrectedgrpcoords,
										SWord	groupindex,
										WorldStuff&	worldptr)
{
	MyGroundVector	pos;
	ShapeNum		shapehit;
	UWord			ghdg;
	MinAnimData		*mad = (MinAnimData*) SHAPE.GetGroupItemAnimHdg(launcher,shapehit,groupindex,&pos,ghdg);
	UWord			animoffset = launcher->Anim.Offset(mad);

	if (mad)
	{
		mad->IsInvisible = 1;

		TransientItem*	newitem;
		newitem = SimplifiedSpriteLaunch(	launcher,
											shapehit,
											1000,
											MOBILE_DEADBRIDGE);
		
		if (newitem)
		{
			newitem->World = noncorrectedgrpcoords;
			newitem->TransRandom = animoffset & 0x0FFF;
			newitem->hdg = (Angles) ghdg;

			SWord	roll,pitch;
			UWord	rp = 0;

			roll = Math_Lib.rnd();
			pitch = Math_Lib.rnd();

			if (roll < 0)
			{
				if (roll < -16384)
					rp = 3;
				else
					rp = 2;
			}
			else
			{
				if (roll > 16384)
					rp = 1;
				else
					rp = 0;

			}

			rp <<= 2;

			if (pitch < 0)
			{
				if (pitch < -16384)
					rp |= 3;
				else
					rp |= 2;
			}
			else
			{
				if (pitch > 16384)
					rp |= 1;
				else
					rp |= 0;

			}

			newitem->TransRandom |= (rp << 12);

			MinAnimData*	el_mad = (MinAnimData*) newitem->Anim;
			el_mad->itemstate = DEAD;

			AddTransientItemToWorld(newitem, worldptr);
		}
	}
}

void	TransObj::MobileDeadBridge(TransientItemPtr transit, WorldStuff& world)
{
	SLong	timeleft = transit->LaunchTime;
	UWord	roff = transit->TransRandom;

	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		SWord	roll,pitch;
		roll = roff & 0xF000;
		roll >>= 12;
		pitch = roll & 3;

		roll >>= 2;

		if (roll < 0)
			roll--;
		else
			roll++;

		roll *= 40;

		if (pitch < 0)
			pitch--;
		else
			pitch++;

		pitch *= 30;

		transit->roll += (Angles) roll;	
		transit->pitch += (Angles) pitch;

		GAndFrictionFixedPitch(transit,RetardedDrag);

		if ((transit->LaunchTime & 0x04)==0)
		{
			SLong	groundheight = GetGroundLevel(transit);
			if (transit->World.Y <= groundheight)
			{
				transit->World.Y = groundheight;
				transit->LaunchTime=0;

				LaunchSplashLarge(transit,world);
			}
		}
	}
	else
	{
		MinAnimData*	mad;
		animptr			adptr = transit->Launcher->Anim;
		adptr += (roff & 0x0FFF);

		mad = (MinAnimData*) adptr;
		mad->IsInvisible = 0;

		AddTransientItemToDeadList(transit);
	}
}

void	TransObj::LaunchDirtyFingers(mobileitem*	launcher, WorldStuff&	worldptr)
{
	if (desiredFPS <= realFPS)
	{
		TransientItem*		newitem;
		MoveGunAnimData*	adptr;
		WeapAnimData*		weapon;
		UWord	newhdg;
		UWord	newpitch;
		SWord	sin_ang, cos_ang;
		SWord	sin_ang2, cos_ang2;
		SLong	vel;
		SLong	velhori,vely;
		SLong	temp;
		SLong	count;
		SLong	fingercnt = 3 + Math_Lib.rnd(4);

		for (count = 0; count < fingercnt; count++)
		{
			newitem = SimplifiedSpriteLaunch(launcher,			
											PLUME2,
											350,MOBILE_DEBRIS);
			if (newitem)
			{
				adptr = (MoveGunAnimData*)newitem->Anim;
				weapon = (WeapAnimData*) &adptr->weaponlaunchers[0];

				SHAPE.InitTrailFields((UByteP)weapon,0,-1,LT_MUDDY);

				LaunchVapourStream((UByteP)weapon,PLUME2);	

				newhdg = Math_Lib.rnd();

				newitem->hdg = (Angles) newhdg;			
				newitem->vel_y = 100000 + (Math_Lib.rnd(200)*1000);
				Float velhori = 50000. + Float(Math_Lib.rnd(70)*1000);
				Float sin_ang, cos_ang;
				Math_Lib.high_sin_cos(Angles(newhdg), sin_ang, cos_ang);
				newitem->vel_x = (velhori * sin_ang);
				newitem->vel_z = (velhori * cos_ang);

				newitem->roll = ANGLES_0Deg;
				AddTransientItemToWorld(newitem,worldptr);
			}
		}
	}
}

void	TransObj::LaunchFlash(mobileitem*	launcher, UByte	damsize, WorldStuff&	worldptr)
{
	TransientItem*		newitem;
	
	newitem = SimplifiedSpriteLaunch((mobileitem*)launcher,FLASH,30,MOBILE_STATIONARY);
	if (newitem)
	{
		AddTransientItemToWorld(newitem,worldptr);
	}
}

void	TransObj::LaunchFingersFire(mobileitem* launcher,
									WorldStuff& worldptr	)
{
	if (WithinVisibleRange(launcher->World,200000))
	{
		TransientItem*	newitem;
		UWord	newhdg;
		SLong	vel;
		SLong	vely;
		SLong	count;
		SLong	cntrand = 3 + Math_Lib.rnd(4);
		SLong	groundheight = GetGroundLevel(launcher) + 250;

		if (launcher->Status.size == AirStrucSize)
			vely = 150;
		else
			vely = 0;

		if (desiredFPS > realFPS)
			cntrand = 2;

		for (count = 0; count < cntrand; count++)
		{
			newitem = LaunchUnguidedMissile(launcher,			
											NapalmFingerShape,	
											1000,MOBILE_DEBRIS);
			if (newitem)
			{
				WeapAnimData*	weapon;
				MoveGunAnimData* adptr = (MoveGunAnimData*)newitem->Anim;

				weapon = (WeapAnimData*) &adptr->weaponlaunchers[0];

				SHAPE.InitTrailFields((UByteP)weapon,0,32000,LT_FUEL);

				LaunchVapourStream((UByteP)weapon,NapalmFingerShape);

				newhdg = Math_Lib.rnd();

				vel = 200000 + (Math_Lib.rnd(150)*1000);

				newitem->World.Y = groundheight;
				newitem->hdg = (Angles) newhdg;			
				newitem->vel_y = 350000-vel;
				Float sin_ang, cos_ang;
				Float	tmpvel = Float(vel);
				Math_Lib.high_sin_cos(Angles(newhdg), sin_ang, cos_ang);
				newitem->vel_x = (tmpvel * sin_ang);
				newitem->vel_z = (tmpvel * cos_ang);
				AddTransientItemToWorld(newitem,worldptr);
			}
		}
	}
}

void	TransObj::LaunchTossedShape(mobileitem*	launcher, SByte	groupindex,Coords3D hittercoords,SLong strength, WorldStuff&	worldptr)
{
	if (WithinVisibleRange(launcher->World,300000))
	{
		if (launcher->Status.size != TransientSize)
		{
			MyGroundVector	pos;
			UWord			realhdg;
			ShapeNum		shapehit;
			MinAnimData		*mad = (MinAnimData*) SHAPE.GetGroupItemAnimHdg(launcher,shapehit,groupindex,&pos,realhdg);
			UWord			animoffset = launcher->Anim.Offset(mad);
			SLong			shpsize;

			if (mad)
			{
				ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(shapehit);
				shpsize = sdptr->Size << 4;

				if (shpsize < 1000)
				{
					SLong	dx,dz,dist;
					SWord	thehdg;

					dx = pos.gx - hittercoords.X;
					dz = pos.gz - hittercoords.Z;

					thehdg = Math_Lib.arctan(dz,dx);
					if (dx > 0)
						thehdg = ANGLES_90Deg - thehdg;
					else
						thehdg = ANGLES_270Deg - thehdg;

					if (strength > 0)
					{
						SLong	vely,maxvel,thesize;
						SLong	maxtoss;
						SLong	hdgintercept = SWord(UWord(thehdg) - realhdg);
						SLong	pitchintercept;
						SWord	pitchmag,hdgmag,hpmag;

						dist = Math_Lib.distance3d(dx,dz,0);
						dist -= shpsize;
						if (dist < 0)
							dist = 0;

						hdgintercept <<= 8;
						hdgintercept /= ANGLES_90Deg;
						if (hdgintercept > 256)
						{
							hdgintercept = 0;
							pitchintercept = 256 - hdgintercept;
						}
						else
							pitchintercept = 256 - hdgintercept;

						pitchmag = (pitchintercept * 127)>>8;
						hdgmag = (hdgintercept * 127)>>8;

						hpmag = hdgmag << 8;
						hpmag |= pitchmag;

						maxtoss = 5000 - dist;
						thesize = 1000 - shpsize;

						maxvel = (500 * strength) / 31;
						maxvel *= thesize;

						if (launcher->Status.size == FORMATIONSIZE)
						{
 							if (	!launcher->Status.deadtime )
 								FormationItemPtr(*launcher)->BreakForm();
						}

						if (maxtoss > 0)
						{
							vely = (maxtoss * maxvel * 6) / 9;
							vely /= 5;
						}
						else
							vely = 0;

						mad->IsInvisible = 1;

						TransientItem*	newitem;
						newitem = SimplifiedSpriteLaunch(	launcher,
															shapehit,
															1000,
															MOBILE_ATEAM);
				
						if (newitem)
						{
							newitem->World.X = pos.gx;
							newitem->World.Y = pos.gy;
							newitem->World.Z = pos.gz;
							newitem->TransRandom = animoffset;
							newitem->hdg = (Angles) realhdg;
							newitem->vel_y = vely;
							newitem->vel_x = thehdg * 1000;
							newitem->vel_z = pitchmag * 1000;

							MinAnimData*	el_mad = (MinAnimData*) newitem->Anim;
							el_mad->itemstate = mad->itemstate;

							if (launcher->Status.size >= MobileSize)
							{
								launcher->movecode = AUTO_NOPPILOT;
								if (launcher==Persons2::PlayerSeenAC)
									Persons2::PlayerGhostAC->movecode=AUTO_NOPPILOT;
							}

							AddTransientItemToWorld(newitem, worldptr);
						}
					}
				}
			}
		}
	}
}

void	TransObj::MobileCollapse(TransientItemPtr transit, WorldStuff& world)
{
	SLong	timeleft = transit->LaunchTime;
	UWord	roff = transit->TransRandom;

	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		SWord	roll,pitch;
		roll = roff & 0xF000;
		roll >>= 12;
		pitch = roll & 3;

		roll >>= 2;

		if (roll < 0)
			roll--;
		else
			roll++;

		roll *= 81;

		if (pitch < 0)
			pitch--;
		else
			pitch++;

		pitch *= 60;

		transit->roll += (Angles) roll;	
		transit->pitch += (Angles) pitch;

		GAndFrictionFixedPitch(transit,0);

		if ((transit->LaunchTime & 0x04)==0)
		{
			UByte	theArea;
			SLong	groundheight = GetGroundLevel(transit,theArea);
			if (transit->World.Y <= groundheight)
			{

				Coords3D	hitcoords;

				transit->World.Y = groundheight;
				transit->LaunchTime=0;

				hitcoords = transit->World;

				DoImpactGround(transit,hitcoords,theArea);
			}
		}
	}
	else
	{

		AddTransientItemToDeadList(transit);
	}
}

void	TransObj::LaunchDirtyBuildingFingers(mobileitem*	launcher, UWord	direction, WorldStuff&	worldptr)
{
	if (desiredFPS <= realFPS)
	{
		if (WithinVisibleRange(launcher->World,300000))
		{
			TransientItem*		newitem;
			MoveGunAnimData*	adptr;
			WeapAnimData*		weapon;
			UWord	newhdg;
			UWord	newpitch;
			SWord	sin_ang, cos_ang;
			SWord	sin_ang2, cos_ang2;
			SLong	vel;
			SLong	velhori,vely;
			SLong	temp;
			SLong	count;
			SLong	fingercnt = 3 + Math_Lib.rnd(4);

			for (count = 0; count < fingercnt; count++)
			{
				newitem = SimplifiedSpriteLaunch(launcher,			
												PLUME2,
												350,MOBILE_DEBRIS);
				if (newitem)
				{
					adptr = (MoveGunAnimData*)newitem->Anim;
					weapon = (WeapAnimData*) &adptr->weaponlaunchers[0];

					SHAPE.InitTrailFields((UByteP)weapon,0,-1,LT_MUDDY);

					LaunchVapourStream((UByteP)weapon,PLUME2);	

					newhdg = direction + (Math_Lib.rnd(ANGLES_180Deg) - ANGLES_90Deg);

					newitem->hdg = (Angles) newhdg;			
					newitem->vel_y = 100000 + (Math_Lib.rnd(100)*1000);
					Float velhori = 150000. + Float(Math_Lib.rnd(70)*1000);
					Float sin_ang, cos_ang;
					Math_Lib.high_sin_cos(Angles(newhdg), sin_ang, cos_ang);
					newitem->vel_x = (velhori * sin_ang);
					newitem->vel_z = (velhori * cos_ang);
					
					newitem->roll = ANGLES_0Deg;
					AddTransientItemToWorld(newitem,worldptr);
				}
			}
		}
	}
}

void	TransObj::LaunchSmallThug(	item*		launcher,
									item*		destination,
									ShapeNum	theshape,
									SLong		gindex,
									SLong		lifeleft	)
{
	TransientItem*	newitem;
	WorldStuff*		worldptr = mobileitem::currworld;
	ShapeNum		shapehit;
	MyGroundVector	pos;
	MinAnimData		*mad = (MinAnimData*) SHAPE.GetGroupItemAnim(destination,shapehit,gindex,&pos);
	UWord			animoffset = destination->Anim.Offset(mad);

	newitem = SimplifiedSpriteLaunch(	destination,	
										theshape,		
										lifeleft,	
										MOBILE_SMALLTHUG);
	
	if (newitem)
	{
		mad->IsBullied = 1;

		ThugAnimData	*adptr = (ThugAnimData*) newitem->Anim;

		if (adptr)
			adptr->panimoff = animoffset;

		if (launcher->Status.size == TRANSIENTSIZE)
			newitem->Launcher = ((TransientItemPtr)launcher)->Launcher;
		else
			newitem->Launcher = launcher;

		newitem->Target = destination;
		newitem->World.X = pos.gx;
		newitem->World.Y = pos.gy;
		newitem->World.Z = pos.gz;

		AddTransientItemToWorld(newitem,*worldptr);
	}
}
void	TransObj::ChooseMusic(AirStrucPtr	ac)
{
	if (ac==Manual_Pilot.ControlledAC2)					
	{
			_Miles.SequenceAudible(MOOD_DOOMED);
	}else if (ac->PlayerInGroup())
	{
			_Miles.SequenceAudible(FIL_MUSIC_SAD);
	}else
	{
		if (ac->nationality == Manual_Pilot.ControlledAC2->nationality)
			_Miles.SequenceAudible(MOOD_ANGRY);
		else
			_Miles.SequenceAudible(MOOD_HOPEFUL);
	}

}
void	TransObj::ExplodeAC(AirStrucPtr	ac, ItemPtr killer, WorldStuff&	worldptr,Bool setdamage)
{

	if (ac == Persons2::PlayerSeenAC)
		_Miles.StopEngine();

	MinAnimData*	mad = (MinAnimData*) ac->Anim;
	if (!mad->IsInvisible && (ac->shape != PDEATH))
	{
		ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(ac->shape);

		ChooseMusic(ac);

		LaunchBigExplosion(ac,worldptr,ac->shape);
		LaunchFingers(ac,worldptr);

		if (WithinVisibleRange(ac->World,200000))
		{
			if (Math_Lib.rnd() > 32767)
				LaunchAircraftFire(ac,ac->World,worldptr);
			else
				LaunchTransientTrail(ac,FireballShape,500,FALSE,worldptr,400);
		}

#ifndef NDEBUG
#ifdef COLTRACE
	UWord cw=GETFPCW();
	::AfxTrace("...EXPLODED!: 0x00%x\n",ac);
	SETFPCW(cw);
#endif
#endif

		if (ac==Manual_Pilot.ControlledAC2)
		{
			if (HitTheDeck)
				Squad_Diary.UpdatePlayerLog(EFS_PILOTLOST);

			if (View_Object)
			{
				SLong	groundheight = GetGroundLevel(ac);
				if ((ac->World.Y-groundheight) > 50000)
					View_Object->SetToDeathView(DEATH_AIRTOAIR);
				else
					View_Object->SetToDeathView(DEATH_AIRTOGROUND);
			}
		}

		if (setdamage)
		{
			if (sdptr->AnimDataSize == AIRCRAFTANIM)
			{
				AircraftAnimData*	adptr = (AircraftAnimData*) ac->Anim;

				SHAPE.ForceDamage(ac,killer,&adptr->TAIL,BS_DEAD,32);
				SHAPE.ForceDamage(ac,killer,&adptr->FINLEFT,BS_DEAD,32);
				SHAPE.ForceDamage(ac,killer,&adptr->FINRIGHT,BS_DEAD,32);
				SHAPE.ForceDamage(ac,killer,&adptr->RIGHTWINGOUT,BS_DEAD,32);
				SHAPE.ForceDamage(ac,killer,&adptr->LEFTWINGOUT,BS_DEAD,32);
				SHAPE.ForceDamage(ac,killer,&adptr->LEFTWINGIN,BS_DEAD,32);
				SHAPE.ForceDamage(ac,killer,&adptr->RIGHTWINGIN,BS_DEAD,32);
			}
			else if (sdptr->AnimDataSize == SIMPLEAIRCRAFTANIM)
			{
				SimpleAircraftAnimData*	adptr = (SimpleAircraftAnimData*) ac->Anim;

				SHAPE.ForceDamage(ac,killer,&adptr->RIGHTWINGOUT,BS_DEAD,32);
				SHAPE.ForceDamage(ac,killer,&adptr->LEFTWINGOUT,BS_DEAD,32);
				SHAPE.ForceDamage(ac,killer,&adptr->LEFTWINGIN,BS_DEAD,32);
				SHAPE.ForceDamage(ac,killer,&adptr->RIGHTWINGIN,BS_DEAD,32);
			}
		}

		if (sdptr->AnimDataSize == AIRCRAFTANIM)
		{
			AircraftAnimData*	adptr = (AircraftAnimData*) ac->Anim;
			adptr->CANOPY = BS_DEAD;
		}

		if (!_Replay.Playback)
		{
			if (ac->nationality == Manual_Pilot.ControlledAC2->nationality)
			{
				if (!HitTheDeck)
					_DamageChat.PlayerSideBlewUp(ac);
				else
					_DamageChat.PlayerSidePiledIn(ac);
			}
			else
			{
				if (killer->Status.size == AIRSTRUCSIZE)
					_DamageChat.OtherSideBlewUp((AirStrucPtr)*killer,(AirStrucPtr)*ac,false);
			}
		}

		mad->IsInvisible = 1;
		mad->itemstate = DEAD;

		if (_DPlay.Implemented)
		{
			ac->Status.deaded=TRUE;
			if (!ac->Status.deadtime)
				ac->Status.deadtime=1;
		}
	}
}

void	TransObj::LaunchGunDot(mobileitem*	launcher, WorldStuff&	worldptr)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(	launcher,	
										SPARK,		
										10,	
										MOBILE_STATIONARY);
	
	if (newitem)
		AddTransientItemToWorld(newitem,worldptr);
}

void TransObj::LaunchSmallFlash(mobileitem* launcher,WorldStuff& worldptr,Bool heightfix)
{
	TransientItem*	newitem;

	newitem = RelativeSpriteLaunch(launcher,launcher->shape,EXPLO,20,MOBILE_BIGEXP);
	if (newitem)
	{
		if (heightfix)
			newitem->World.Y += 200;

		if ((launcher->Status.size >= MovingSize) && (launcher->Status.size != TransientSize))
			newitem->Target = launcher;

		_Miles.PlaySample((FileNum) (FIL_SFX_EXPLOSION_OILDRUM1+Math_Lib.rnd(5)), newitem);
		AddTransientItemToWorld(newitem,worldptr);
	}
}

void TransObj::LaunchTransientTrail(mobileitem* launcher,
									ShapeNum	theShape,
									SLong		maxlife,
									Bool		throwit,
									WorldStuff& worldptr,
									SLong		totaltime,
									Bool		onGround	)
{
	TransientItem*	newitem;

	newitem = LaunchGuidedMissile(launcher,launcher,ShockwaveShape,Math_Lib.rnd(50),MOBILE_RICOCHET);
	if (newitem)
	{
		if (totaltime < 65536)
			newitem->TmpLaunchTime = totaltime;
		else
			newitem->TmpLaunchTime = 65535;

		newitem->TransRandom = theShape;
		newitem->hdg = (Angles) throwit;
		newitem->pitch = (Angles) maxlife;
		if (onGround)
			newitem->TransRandom |= 0x8000;

		AddTransientItemToWorld(newitem,worldptr);
	}
}

void TransObj::KillLauncherComms(AirStrucPtr	ac)
{
	WorldStuff	*world = mobileitem::currworld;

	SHAPE.DetatchAllVapourStreams(ac);

	{
		ExplodeAC(ac,ac,*world,FALSE);						
	}

	Art_Int.BreakOff(ac);
	ac->BreakForm();

}

void	TransObj::LaunchJunk(	mobileitem*	launcher,
								ShapeNum	theShape,
								Coords3D&	pos,
								WorldStuff&	worldptr		)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(	launcher,
										theShape,
										50,
										MOBILE_GANDF);
	if (newitem)
	{
		newitem->hdg = (Angles) (launcher->hdg + Math_Lib.rnd(ANGLES_30Deg) - ANGLES_15Deg);
		newitem->pitch = (Angles) Math_Lib.rnd();

		newitem->vel_ = launcher->vel_;
		newitem->vel_y = launcher->vel_y;
		newitem->vel_x = launcher->vel_x;
		newitem->vel_z = launcher->vel_z;

		AddTransientItemToWorld(newitem,worldptr);
	}
}

void	TransObj::LaunchTimeBomb(ItemPtr	launcher,ULong animoffset,WorldStuff& worldptr)
{
	animptr	AnimPtr = launcher->Anim;
	ULong	currdam = AnimPtr[(int)animoffset];
	ULong	maxtime = (15000*(BS_DEAD-currdam))/(BS_DEAD-BS_DAMLV2);

	TransientItem*	newitem;
	newitem = SimplifiedSpriteLaunch(	launcher,
										EMPTY,
										maxtime + Math_Lib.rnd(maxtime),
										MOBILE_SCALEFIST	);
	if (newitem)
	{
		MinAnimData*	mad = (MinAnimData*) newitem->Anim;
		mad->IsInvisible = 1;

		newitem->TransRandom = animoffset;
 		newitem->DrawOffset = (newitem->LaunchTime / 2);

		AddTransientItemToWorld(newitem,worldptr);
	}
}

void TransObj::MobileScaleFist(TransientItemPtr transit,WorldStuff&)
{
	SWord	frametime = Timer_Code.FRAMETIME;

	SLong	timeleft = transit->LaunchTime;
	if (timeleft)
	{
		transit->LaunchTime -= frametime;
		if (transit->LaunchTime <= transit->DrawOffset)
		{
			animptr	animPtr = transit->Launcher->Anim;
			UWord	damval = animPtr[transit->TransRandom];

			damval += ((BS_DEAD-BS_DAMLV2)/2);

			transit->DrawOffset = 0;

			SHAPE.ForceDamage(transit->Launcher,transit->Launcher,&animPtr[transit->TransRandom],(BitStates)damval,32);
		}
	}
	else
	{
		animptr	animPtr = transit->Launcher->Anim;

		SHAPE.ForceDamage(transit->Launcher,transit->Launcher,&animPtr[transit->TransRandom],BS_DEAD,32);

		AddTransientItemToDeadList(transit);
	}
}

void	TransObj::AddTransientItemToTrailList(TransientItemPtr	newitem)
{
	SLong				newslot = StaticTrailIndex;

	while (StaticTrailList[newslot].item)
	{
		if (newslot < MaxTrails)
			newslot++;
		else
			break;
	}

	while (StaticTrailList[newslot].item)
	{
		if (newslot > 0)
			newslot--;
		else
			break;
	}
#ifndef NDEBUG
#pragma message("AddTransientItemToTrailList debug!!")
	for (int index=0; index < MaxTrails; index++)
	{
		if (StaticTrailList[index].item==newitem)
			INT3;
	}
#endif

	StaticTrailIndex = newslot;
	if (StaticTrailList[StaticTrailIndex].item==NULL)
	{
		StaticTrailList[StaticTrailIndex].item = newitem;
		StaticTrailList[StaticTrailIndex].time = View_Object->TimeOfDay();
		StaticTrailCnt++;
	}
}

void	TransObj::RemoveTransientItemFromTrailList(TransientItemPtr	deaditem)
{
	SLong	index;
	for (index=0; index < MaxTrails; index++)
	{
		if (StaticTrailList[index].item == deaditem)
		{
			StaticTrailList[index].item = NULL;
			StaticTrailList[index].time = 0xFFFFFFFF;
			StaticTrailIndex = index;
			StaticTrailCnt--;					
			break;
		}
	}
}

void	TransObj::CleanUpTrailList()
{
	SmokeTrailAnimData*		adptr;
	SLong	index;
	for (index=0; index < MaxTrails; index++)
	{

		StaticTrailList[index].item = NULL;
		StaticTrailList[index].time = 0xFFFFFFFF;
	}

	StaticTrailCnt = 0;
}

void	TransObj::ScanTrailListAndSave()
{
}

void	TransObj::LaunchReplayTrail(Coords3D&			cpos,
									UByteP				usmkptr,
									UByteP				thelist	)
{
	ReplaySmlSmkStruc*	smkptr = (ReplaySmlSmkStruc*) usmkptr;
	TransientItemPtr	newitem;
	newitem = SimplifiedSpriteLaunch(	(MobileItemPtr)Persons2::ConvertPtrUID((UniqueID)smkptr->uniqueid),
										SMKSHP,	
										smkptr->lifetime,
										MOBILE_STATIONARY);

	if (newitem)
	{
		WorldStuff*			worldptr = mobileitem::currworld;
		SmokeTrailAnimData*	adptr = (SmokeTrailAnimData*) newitem->Anim;

		newitem->World.X = cpos.X;
		newitem->World.Y = cpos.Y;
		newitem->World.Z = cpos.Z;

		adptr->weaponlaunchers[0].hdg = -1;
		adptr->weaponlaunchers[0].pitch = -1;
		adptr->weaponlaunchers[0].LauncherType = LT_VAPOUR;
		adptr->nopoints = smkptr->nopoints;
		adptr->thelist = PORT_P2H(thelist);
		adptr->lifetime = smkptr->lifetime;
		adptr->SmkDescIndex = smkptr->smkindex;
		adptr->currTime = smkptr->currTime;

		AddTransientItemToTrailList(newitem);
		AddTransientItemToWorld(newitem,*worldptr);

		trailcounter++;
	}
}

void	TransObj::LaunchNapalmImpacted(mobileitem* launcher,WorldStuff& worldptr)
{
	TransientItem*	newitem;
	int				dx, dz, thedist;
	int				i;
	SLong			wx, wz, noblobs;

	wx = launcher->World.X;
	wz = launcher->World.Z;

	thedist = 750;
	
	newitem = SimplifiedSpriteLaunch((mobileitem*)launcher,EXPLO,20,MOBILE_STATIONARY);
	if (newitem)
	{
		AddTransientItemToWorld(newitem,worldptr);
	}

	newitem = SimplifiedSpriteLaunch(	launcher,			
										NAPBLB,
										240,			
										MOBILE_BURNIT);		
	if (newitem)											
	{

		Three_Dee.pMigLand->GetShadowAngles(newitem->World,newitem->hdg,newitem->pitch,newitem->roll);

		newitem->Status.deadtime = 1;

		newitem->TransRandom = 50 << 8;
		newitem->TransRandom |= 240;

		if (launcher->Status.size == TRANSIENTSIZE)
			newitem->Launcher = ((TransientItemPtr)launcher)->Launcher;

		AddTransientItemToWorld(newitem,worldptr);			
	}

	if (desiredFPS <= realFPS)
	{
		int				count;
		for (count = 0; count < 8; count++)			
		{
			newitem = SimplifiedSpriteLaunch(launcher,SPARK,LIFETIME_DEBRISLNCHR,MOBILE_GANDF);
			if (newitem)
			{
				SLong	vely = 150000 + (Math_Lib.rnd(150)*1000);

				newitem->hdg = (Angles) Math_Lib.rnd();			
				newitem->vel_y = vely;							
				Float	velhori = 300000. - Float(vely);
				Float sin_ang, cos_ang;
				Math_Lib.high_sin_cos(newitem->hdg, sin_ang, cos_ang);
				newitem->vel_x = velhori * sin_ang;
				newitem->vel_z = velhori * cos_ang;

				AddTransientItemToWorld(newitem,worldptr);
			}
		}
	}
}

void TransObj::MobileCanopy(TransientItemPtr transit, WorldStuff&	world)
{
	SLong	timeleft = transit->LaunchTime;
	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		SWord	pitch = transit->pitch + 100;

		transit->pitch = (Angles) pitch;

		
	}
	else
	{
		UWord	blokesleft = transit->TransRandom & 0xFF;
		UWord	totblokes = transit->TransRandom>>8;

		if (blokesleft && (MobileItemPtr(transit->Launcher)->movecode != AUTO_SPAREAC))
		{

			EjectParachutist(MobileItemPtr(transit->Launcher),blokesleft,totblokes,world);

			transit->TransRandom = (totblokes<<8) + blokesleft;

			if (!blokesleft)
				transit->LaunchTime = 250;
			else
				transit->LaunchTime = 50 + Math_Lib.rnd(50);
		}
		else
			AddTransientItemToDeadList(transit);
	}
}

void	TransObj::LaunchCollapse(	ItemPtr	launcher,
									Coords3D& noncorrectedgrpcoords,
									SWord	groupindex,
									WorldStuff&	worldptr)
{
	MyGroundVector	pos;
	ShapeNum		shapehit;
	UWord			ghdg;
	MinAnimData		*mad = (MinAnimData*) SHAPE.GetGroupItemAnimHdg(launcher,shapehit,groupindex,&pos,ghdg);
	UWord			animoffset = launcher->Anim.Offset(mad);

	if (mad)
	{
		mad->IsInvisible = 1;

		TransientItem*	newitem;
		newitem = SimplifiedSpriteLaunch(	launcher,
											shapehit,
											1000,
											MOBILE_COLLAPSE);
		
		if (newitem)
		{
			newitem->World = noncorrectedgrpcoords;
			newitem->TransRandom = animoffset & 0x0FFF;
			newitem->hdg = (Angles) ghdg;

			SWord	roll,pitch;
			UWord	rp = 0;
			SLong	velx = 10000;
			SLong	velz = 10000;

			roll = Math_Lib.rnd();
			pitch = Math_Lib.rnd();

			if (roll < 0)
			{
				rp = 2;
				velx *= -1;
			}
			else
			{
				if (roll > 16384)
					rp = 0;
			}

			rp <<= 2;

			if (pitch < 0)
			{
				rp |= 2;
				velz *= -1;
			}
			else
			{
				rp |= 0;
			}

			newitem->TransRandom |= (rp << 12);
			newitem->vel_x = velx;
			newitem->vel_z = velz;

			MinAnimData*	el_mad = (MinAnimData*) newitem->Anim;
			el_mad->itemstate = DEAD;

			AddTransientItemToWorld(newitem, worldptr);
		}
	}
}

static int lastsector=0;
static int lastheight=0;
SLong	TransObj::GetGroundLevel(ItemBase*	itm)
{
	SLong	height = 0;
	if (itm->World.Y < HIGHESTGROUND)
		height = Land_Scape.GetGroundLevel(itm->World);
	return (height);
}

SLong	TransObj::GetGroundLevel(ItemBase*	itm,UByte&	theArea)
{
	SLong	height = 0;
	if (itm->World.Y < HIGHESTGROUND)
	{
		height = Land_Scape.GetGroundLevel(itm->World,&theArea);
		theArea &= AT_MASK;
	}

	return (height);
}

void	TransObj::LaunchAmmoBoxes(mobileitem* launcher,UByte gindex,Coords3D &hittercoords,SLong strength,WorldStuff& worldptr)
{
	MyGroundVector	pos;
	ShapeNum		shapehit;
	TransientItem*	newitem;
	UWord			realhdg;
	MinAnimData*	mad = (MinAnimData*) SHAPE.GetGroupItemAnimHdg(launcher,shapehit,gindex,&pos,realhdg);
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(shapehit);
	SLong			halfboxes = ((sdptr->Size << 4) / 176) / 2;
	SLong			noboxes = halfboxes + Math_Lib.rnd(halfboxes);
	SLong			count;
	SLong			shpsize = sdptr->Size << 4;
	SLong			dx,dz,dist;
	SWord			thehdg;

	dx = pos.gx - hittercoords.X;
	dz = pos.gz - hittercoords.Z;

	thehdg = Math_Lib.arctan(dz,dx);
	if (dx > 0)
		thehdg = ANGLES_90Deg - thehdg;
	else
		thehdg = ANGLES_270Deg - thehdg;

	mad->itemstate = DEAD;

	if (strength > 0)
	{
		SLong	vely,maxvel,thesize;
		SLong	maxtoss;
		SLong	hdgintercept = SWord(UWord(thehdg) - realhdg);
		SLong	pitchintercept;
		SWord	pitchmag,hdgmag,hpmag;

		dist = Math_Lib.distance3d(dx,dz,0);
		dist -= shpsize;
		if (dist < 0)
			dist = 0;

		hdgintercept <<= 8;
		hdgintercept /= ANGLES_90Deg;
		if (hdgintercept > 256)
		{
			hdgintercept = 0;
			pitchintercept = 256 - hdgintercept;
		}
		else
			pitchintercept = 256 - hdgintercept;

		pitchmag = (pitchintercept * 127)>>8;
		hdgmag = (hdgintercept * 127)>>8;

		hpmag = hdgmag << 8;
		hpmag |= pitchmag;

		maxtoss = 5000 - dist;
		thesize = 1000 - shpsize;

		maxvel = (500 * strength) / 31;
		maxvel *= thesize;

		if (maxtoss > 0)
		{
			vely = (maxtoss * maxvel * 6) / 9;
			vely /= 5;
		}
		else
			vely = 0;

		if (desiredFPS > realFPS)
			noboxes = 2;

		for (count = 0; count < noboxes; count++)
		{
			newitem = SimplifiedSpriteLaunch(	launcher,
												CLUSTA,
												LIFETIME_DEBRISLNCHR,
												MOBILE_DEBRIS);
			if (newitem)
			{
				newitem->World.X = pos.gx;
				newitem->World.Y = pos.gy;
				newitem->World.Z = pos.gz;

				newitem->TransRandom = Math_Lib.rnd();
				newitem->hdg = (Angles) (thehdg + Math_Lib.rnd(ANGLES_90Deg) - ANGLES_45Deg);
				newitem->vel_y = vely;
				Float velhori = Float((maxvel - vely)*1000);
				Float sin_ang, cos_ang;
				Math_Lib.high_sin_cos(newitem->hdg, sin_ang, cos_ang);
				newitem->vel_x = velhori * sin_ang;
				newitem->vel_z = velhori * cos_ang;

				AddTransientItemToWorld(newitem,worldptr);
			}
		}
	}
}

Bool	TransObj::WithinVisibleRange(Coords3D&	pos, SLong maxrange)
{
	if (View_Point)
	{
		float	deltax = float(pos.X - View_Point->World.X);
		float	deltay = float(pos.Y - View_Point->World.Y);
		float	deltaz = float(pos.Z - View_Point->World.Z);
		float	frange = float(maxrange);

		if ((deltax*deltax+deltay*deltay+deltaz*deltaz) < (frange*frange))
			return TRUE;

	}

	return FALSE;
}

void	TransObj::LaunchBoatSink(ItemPtr		launcher,
								 Coords3D&		noncorrectedgrpcoords,
								 SWord		groupindex,
								 WorldStuff&	worldptr)
{
	MyGroundVector	pos;
	ShapeNum		shapehit;
	UWord			ghdg;
	MinAnimData		*mad = (MinAnimData*) SHAPE.GetGroupItemAnimHdg(launcher,shapehit,groupindex,&pos,ghdg);
	UWord			animoffset = launcher->Anim.Offset(mad);

	if (mad)
	{
		mad->IsInvisible = 1;

		TransientItem*	newitem;
		newitem = SimplifiedSpriteLaunch(	launcher,
											shapehit,
											1000,
											MOBILE_SINK);
		
		if (newitem)
		{
			newitem->World = noncorrectedgrpcoords;
			newitem->TransRandom = animoffset & 0x0FFF;
			newitem->hdg = (Angles) ghdg;

			SWord	pitch;
			UWord	rp = 0;

			pitch = Math_Lib.rnd();

			rp <<= 2;

			if (pitch < 0)
			{
				if (pitch < -16384)
					rp |= 3;
				else
					rp |= 2;
			}
			else
			{
				if (pitch > 16384)
					rp |= 1;
				else
					rp |= 0;

			}

			newitem->TransRandom |= (rp << 12);

			MinAnimData*	el_mad = (MinAnimData*) newitem->Anim;
			el_mad->itemstate = DEAD;

			AddTransientItemToWorld(newitem, worldptr);
		}

		if (WithinVisibleRange(launcher->World,1000000))
		{
			SLong		index;
			Coords3D	backuppos = launcher->World;
			SLong		randxz;
			SLong		maxdingys = Math_Lib.rnd(5);

			for (index = 0; index < maxdingys; index++)
			{
				randxz = Math_Lib.rnd(5000) - 2500;

				launcher->World = noncorrectedgrpcoords;
				launcher->World.X += randxz;
				launcher->World.Z += randxz;

				LaunchDingyChap(MobileItemPtr(launcher),worldptr);
			}

			launcher->World = backuppos;
		}
	}
}

Bool	TransObj::KillOldestTrail(ItemPtr	itm)
{
	if (itm->Status.size == AIRSTRUCSIZE)
	{
		SLong	index;
		ULong	oldest = 0xFFFFFFFF;
		SLong	killindex = -1;

		for (index=0; index < MaxTrails; index++)
		{
			if (StaticTrailList[index].time < oldest)
			{
				oldest = StaticTrailList[index].time;
				killindex = index;
			}
		}

		if (killindex > -1)
		{
			AddTransientItemToDeadList(StaticTrailList[killindex].item);
			StaticTrailList[killindex].time = 0xFFFFFFFF;
			return TRUE;
		}
	}

	return FALSE;
}

void	TransObj::LaunchFakeDelayedExplosion(mobileitem*	launcher, WorldStuff&	worldptr	)
{
	SLong			delay;
	TransientItem*	newitem;

	delay = 150 + Math_Lib.rnd(150);

	newitem = LaunchGuidedMissile(launcher,launcher,
									InvisibleLauncher,delay,MOBILE_DELEXP);

	if (newitem)
	{
		newitem->TransRandom = 4;		

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::LaunchCarpetStrike(mobileitem*	launcher, WorldStuff&	worldptr	)
{
}

void	TransObj::PointBlokes(ItemPtr	launcher, ShapeNum troopshape, Coords3D&	realpos, SLong	maxtroops, Coords3D*	placelist, SLong placecnt)
{
	bool	lowpriority = false;
	if (desiredFPS > realFPS)
	{
		maxtroops = 1 + (maxtroops>>1);
		lowpriority = true;
	}

	SLong			count;
	TroopAnimData*	adptr;
	Bool			dim;
	SLong			groundheight = Land_Scape.GetGroundLevel(realpos);
	TransientItem*	newitem;
	SLong			randindex;

	if (placecnt && placelist)
		dim = FALSE;
	else
		dim = TRUE;

	int	stripno;
	if (launcher->OverFrance())
		stripno = CLOTHING_LWPILOT;
	else
		stripno = CLOTHING_RAFPILOT;

	for (count = 0; count < maxtroops; count++)
	{
		newitem = SimplifiedSpriteLaunch(launcher,troopshape,LIFETIME_TROOP,MOBILE_TROOP);
		if (newitem)
		{

			adptr = (TroopAnimData*) newitem->Anim;
			adptr->oncourse = FALSE;
			adptr->homing = FALSE;
			adptr->stripno = stripno;
			if (!dim)
			{
				randindex = placecnt-Math_Lib.rnd(maxtroops);
				if (randindex < 0)
					randindex = placecnt-1;

				adptr->xpos = placelist[randindex].X;								
				adptr->ypos = placelist[randindex].Y;
				adptr->zpos = placelist[randindex].Z;

				if (Math_Lib.rnd()<60000)
				{
					Anim_Control.SetPlayerAnim(newitem,ANIMATION_RUN);
					adptr->homing = TRUE;
				}
				else
					Anim_Control.SetPlayerAnim(newitem,ANIMATION_RUNCHICKEN);
			}
			else
				Anim_Control.SetPlayerAnim(newitem,ANIMATION_RUNCHICKEN);

			newitem->World.X = realpos.X + Math_Lib.rnd(1000) - 500;
			newitem->World.Y = groundheight;								
			newitem->World.Z = realpos.Z + Math_Lib.rnd(1000) - 500;

			UWord		randval = Math_Lib.rnd();
			Float		vel = 60000. + (Float(randval)*0.457763671875);

			newitem->hdg = (Angles) randval;
			newitem->vel_y = 0;

			Float sin_ang, cos_ang;
			Math_Lib.high_sin_cos(newitem->hdg, sin_ang, cos_ang);
			newitem->vel_x = vel * sin_ang;
			newitem->vel_z = vel * cos_ang;
			newitem->vel_ = vel;


			newitem->TransRandom = 50;

			if (lowpriority)
				newitem->TimeOfLaunch -= 3000;

			AddTransientItemToWorld(newitem, *newitem->currworld);
		}
	}
}

void	TransObj::ReduceBulkStores(AirStrucPtr	ac, UByteP	aptr)
{
	if (!Save_Data.gamedifficulty[GD_UNLIMITEDARM])
	{
		PolyPitAnimData*	adptr = (PolyPitAnimData*) aptr;
		SLong	loss = adptr->acprevammoleft - adptr->acgunammoleft;
		if (loss > 0)
		{
			SLong		lastknownstation = adptr->lastweapindex;
			SLong		count;
			SLong		index;
			LnchrType	currentweapon = (LnchrType) (adptr->weaponlaunchers[lastknownstation].LauncherType & LT_MASK);
			SLong		massGone;
			SLong		stationpass[8];
			SLong		stationlist[8];
			SLong		tmpstatcnt;

			adptr->acprevammoleft = adptr->acgunammoleft;

			for (index = 0; index < adptr->nolaunchers; index++)
			{
				if ((adptr->weaponlaunchers[index].LauncherType & LT_MASK) == currentweapon)
				{
					count = adptr->prevammo[index] - adptr->weaponlaunchers[index].LoadedStores;
					if (count > 0)
						SHAPE.ReduceLauncherLoad(ac,index,count);

					adptr->prevammo[index] = adptr->weaponlaunchers[index].LoadedStores;
				}
			}
		}
	}
}

bool	TransObj::LaunchReplayWeapon(UByteP	armeddata, UByte	noInGroup)
{
	ArmedTransient*		at = (ArmedTransient*)armeddata;
	TransientItemPtr	newitem;
	item*				launcher = (item*) Persons2::ConvertPtrUID((UniqueID)at->launcher);
	bool				retval = true;


 	newitem = SimplifiedSpriteLaunch(	launcher,
										(ShapeNum)at->shape,
										at->lifetime,
										(AutoMoveCodeTypeSelect)at->movecode);
	if (newitem)
	{
		newitem->World.X = at->Pos.X;
		newitem->World.Y = at->Pos.Y;
		newitem->World.Z = at->Pos.Z;

		newitem->hdg=at->hdg;
		newitem->pitch=at->pitch;

		newitem->vel_x = at->vel_x;
		newitem->vel_y = at->vel_y;
		newitem->vel_z = at->vel_z;
		newitem->isArmed = 1;
		if (at->strength)
		{
			MissileAnimData*	adptr = (MissileAnimData*)newitem->Anim;
			adptr->hitstrength = at->strength;

			newitem->TransRandom = 50 - at->lifetime;
		}
		else
		{
			newitem->TransRandom = at->transrandom;
			if (at->trailindex)
			{
				MoveGunAnimData*	adptr = (MoveGunAnimData*)newitem->Anim;
				adptr->weaponlaunchers[0].hdg = at->trailindex;
				adptr->weaponlaunchers[0].pitch = -1;
				adptr->weaponlaunchers[0].LauncherType = LT_FUEL;
			}
		}

		newitem->Status.deadtime = at->deadtime;

		if (noInGroup)
			retval = SHAPE.ReadReplayGroup(newitem,noInGroup);

		AddTransientItemToWorld(newitem,*newitem->currworld);
	}

	return retval;
}

void TransObj::LaunchSnapFlash(mobileitem* launcher,WorldStuff& worldptr)
{
	TransientItem*	newitem;

	newitem = RelativeSpriteLaunch(launcher,launcher->shape,SMFLSH,20,MOBILE_BIGEXP);
	if (newitem)
	{
		if ((launcher->Status.size >= MovingSize) && (launcher->Status.size != TransientSize))
			newitem->Target = launcher;

		_Miles.PlaySample((FileNum) (FIL_SFX_EXPLOSION_OILDRUM1+Math_Lib.rnd(5)), newitem);
		AddTransientItemToWorld(newitem,worldptr);
	}

	LaunchSparkDebris(launcher,worldptr);
	LaunchDebris(launcher,ACBTS0,4,8,worldptr);
}

void TransObj::LaunchDirtSpark(mobileitem* launcher,WorldStuff& worldptr, bool dosound)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(launcher,RicochetSmokeShape,30,MOBILE_STATIONARY);
	if (newitem)
		AddTransientItemToWorld(newitem,worldptr);

	newitem = SimplifiedSpriteLaunch(launcher,BULGND,170,MOBILE_STATIONARY);
	if (newitem)
	{
		if (dosound)
			_Miles.PlaySample((FileNum)(FIL_SFX_RICOCHET_HARD_SURFACE1+Math_Lib.rnd(4)),newitem);
		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransientItem::CalcVels()
{

	Float	vx, vz, vh, vy, vel;
 	Float	sin_ang, cos_ang;

	if (vel_)
	{
		vel = Float(vel_);

		Math_Lib.high_sin_cos(pitch, sin_ang, cos_ang);

		vy = vel * sin_ang;
		vh = vel * cos_ang;

		Math_Lib.high_sin_cos(hdg, sin_ang, cos_ang);

		vx = vh * sin_ang;
		vz = vh * cos_ang;

		vel_x = vx;
		vel_y = vy;
		vel_z = vz;
	}
	else
		vel_x = vel_y = vel_z = 0;

	if (Launcher->Status.size >= MOBILESIZE)
	{
		mobileitem*	daddy = (mobileitem*)Launcher;

		vel_x += daddy->vel_x;
		vel_y += daddy->vel_y;
		vel_z += daddy->vel_z;
		vel_ += daddy->vel_;
	}
}

void	TransObj::ClearWeaponChain(mobileitem*	launcher, ULong	lastbullet, ULong wpIndex)
{
	if (launcher->Status.size == AIRSTRUCSIZE)
	{
		MoveGunAnimData*	ladptr = (MoveGunAnimData*) launcher->Anim;

		if (lastbullet)
		{
			if (ladptr->weaponlaunchers[wpIndex].currLink == lastbullet)
				ladptr->weaponlaunchers[wpIndex].currLink = NULL;
		}
		else
		{
			SLong	lIndex;

			for (lIndex=0; lIndex < ladptr->nolaunchers; lIndex++)
				ladptr->weaponlaunchers[lIndex].currLink = NULL;
		}
	}
}

DeathTollLink::DeathTollLink(MinAnimData*	mad, DeathTollLink*	pLast)
{
	adptr = mad;
	next = pLast;
}

DeathTollLink::~DeathTollLink()
{
	if (this)
	{
		adptr->IsBullied = 0;

		delete next;
	}
}

void	TransObj::MobileSuperBomb(TransientItemPtr	transit, WorldStuff&	world)
{
	SLong	timeleft = transit->LaunchTime;
	if (timeleft)
	{
		UWord	currelmt = transit->TransRandom;
		SLong	countdown = SLong(currelmt & 0xFF);

		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		if (!countdown)
		{
			if (transit->World.Y < HIGHESTGROUND)
			{
				ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(transit->shape);
				if (SHAPESTUFF.GetShapeScale(sdptr) == SHP_GRP)
				{
					UByteP		instr_ptr = (UByteP )sdptr + sdptr->liveshpref;
					SLong		xpos,ypos,zpos;
					ShapeNum	newshp;
					MinAnimData*	mad;
					animptr		adptr = transit->Anim;
					SLong		index;
					SLong		gheight;
					UByte		theArea;
					Coords3D	coords;
										
					currelmt >>= 8;
					if (currelmt)
					{
						index = 1;

						while (SHAPE.GetGroupElement(instr_ptr,newshp,xpos,ypos,zpos))
						{
							if (index == currelmt)
							{
								coords = transit->World;
								coords.X += xpos;
								coords.Y += ypos;
								coords.Z += zpos;

								gheight = Land_Scape.GetGroundLevel(coords,&theArea);
								if (coords.Y <= gheight)
								{
									mad = (MinAnimData*) adptr;
									mad->IsInvisible = 1;
		
									coords.Y = gheight + METRES01;
			
									theArea &= AT_MASK;

									DoImpactGround(transit,coords,theArea,newshp,adptr);

									transit->TransRandom = 0;
								}

								break;
							}
							else
							{
								index++;
								adptr += SHAPE.GetElementAnimOffset(newshp);
							}
						}
					}
					else
					{
						SLong		closestground, gdiff;
						bool		hitonce = false;
						SLong		element;

						element = 0;
						index = 1;

						closestground = HIGHESTGROUND;

						while (SHAPE.GetGroupElement(instr_ptr,newshp,xpos,ypos,zpos))
						{
							mad = (MinAnimData*) adptr;
							if (!mad->IsInvisible)
							{
								coords = transit->World;
								coords.X += xpos;
								coords.Y += ypos;
								coords.Z += zpos;

								gheight = Land_Scape.GetGroundLevel(coords,&theArea);
								gdiff = coords.Y - gheight;
								if (gdiff < closestground)
								{
									if (gdiff <= 0)
									{
											mad->IsInvisible = 1;
											coords.Y = gheight + METRES01;
			
											theArea &= AT_MASK;

											DoImpactGround(transit,coords,theArea,newshp,adptr);

											hitonce = true;
									}
									else
									{
										closestground = gdiff;
										element = index;
									}
								}
							}

							index++;
							adptr += SHAPE.GetElementAnimOffset(newshp);
						}

						if (closestground==HIGHESTGROUND)
						{

							transit->TransRandom = 0;
							transit->LaunchTime = 0;
						}
						else
						{
							SLong	vely = transit->vel_y / 1000;
							if (vely)
							{
								SLong	time = closestground / vely;

								if (time > 200)
									transit->TransRandom = 100;
								else
									transit->TransRandom = element<<8;
							}
							else
								transit->TransRandom = 100;
						}
					}
				}
			}
		}
		else
		{
			countdown -= Timer_Code.FRAMETIME;
			if (countdown < 0)
				countdown = 0;

			transit->TransRandom = (currelmt & 0xFF00) + UWord(countdown);
		}

		if (transit->LaunchTime)
		{
			GAndFriction(transit,50);
			AddWindDrift(transit);
		}

		transit->BombPitch();
	}
	else
		AddTransientItemToDeadList(transit);
}

void	TransObj::DoImpactGround(TransientItem* transit, Coords3D& coords, UByte theArea, ShapeNum newshp, animptr adptr)
{
	TransientItem*	tmpitem = new TransientItem;
	if (tmpitem)
	{
		*tmpitem = *transit;

		tmpitem->shape = newshp;
		tmpitem->Anim = adptr;
		tmpitem->World = coords;

		DoImpactGround(tmpitem,coords,theArea);

		tmpitem->Anim = ANIM_NULL;

		delete tmpitem;
	}
}

void	TransObj::LaunchSuperBomb(mobileitem*	launcher, ShapeNum theShape, Coords3D& pos, WorldStuff&	worldptr)
{
	ShapeNum	bombShape = (ShapeNum)(SBG00+launcher->shape-SAG00);
	TransientItem*	newitem;
	newitem = LaunchUnguidedMissile(	launcher,				
										bombShape,
										LIFETIME_BOMB,
										MOBILE_SUPERBOMB	);

	if (newitem)
	{
		newitem->World.X += pos.X;
		newitem->World.Y += pos.Y;
		newitem->World.Z += pos.Z;

		if (launcher->Status.size == TRANSIENTSIZE)
			newitem->Launcher = ((TransientItem*)launcher)->Launcher;
		
		if (AirStrucPtr(*launcher)->fly.numinsag && AirStrucPtr(*launcher)->fly.expandedsag)
			SHAPE.GroupMemberInherit(launcher,bombShape,theShape,newitem->Anim);
		else
			SHAPE.GroupAnimInherit(launcher->shape,bombShape,theShape,launcher->Anim,newitem->Anim);

		if (launcher->Status.size == AIRSTRUCSIZE)
		{
			AirStrucPtr	ac = (AirStrucPtr)launcher;
#ifndef	_NO_RADIOCHATTER_			
			if (ac->classtype->phrasename == PHRASE_HE111)
			{
#endif
				newitem->TmpLaunchTime = newitem->LaunchTime;
				newitem->pitch = (Angles)(UWord(ANGLES_60Deg) + Math_Lib.rnd(ANGLES_30Deg));
#ifndef	_NO_RADIOCHATTER_			
			}
			else
				newitem->TmpLaunchTime = 0;
#endif
		}

		newitem->isArmed = 1;

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::LaunchSAGTransient(mobileitem*	launcher, ShapeNum theShape, Coords3D&	grpCoords, int groupindex, WorldStuff& worldptr)
{
	MyGroundVector	pos;
	ShapeNum		shapehit;
	UWord			ghdg;
	UByteP			adptr = (UByteP)SHAPE.GetGroupItemAnimHdg(launcher,shapehit,groupindex,&pos,ghdg);
	MinAnimData*	mad = (MinAnimData*) adptr;

	if (SHAPESTUFF.GetShapePtr(shapehit)->AnimDataSize == SIMPLEAIRCRAFTANIM)
	{
		SimpleAircraftAnimData*	sadptr = (SimpleAircraftAnimData*) adptr;
		if (sadptr->OTHER == 255)
			sadptr->OTHER = 254;
	}

	if (!mad->IsInvisible)
	{
		TransientItem*	newitem;
		newitem = LaunchUnguidedMissile(	launcher,				
											shapehit,
											3000,
											MOBILE_DEADAC	);

		if (newitem)
		{
			SLong			size = SHAPE.GetAnimDataSize(shapehit);
			UByteP			from = adptr;
			UByteP			to = &newitem->Anim;

			memcpy(to,from,size);

			mad->itemstate = DEAD;
			mad->IsInvisible = 1;

			mad = (MinAnimData*)newitem->Anim;
			mad->itemstate = DYING;

			newitem->Launcher = NULL;

			if (Math_Lib.rnd() > 48000)
			{
				TransientItemPtr	fireitem = TransientItemPtr(LaunchAircraftFire(newitem,newitem->World,worldptr));
				if (fireitem)
				{
					fireitem->Target = newitem;

					newitem->Target = fireitem;
					newitem->isOwned = 1;
				}
			}

			AddTransientItemToWorld(newitem, worldptr);
		}
	}
	else
		mad->itemstate = DEAD;
}

void TransObj::MobileDeadAC(TransientItemPtr	transit, WorldStuff& world)
{
	int timeleft=transit->LaunchTime;

	if (timeleft)
	{
		if (transit->Launcher && (transit->Launcher->Status.size == AIRSTRUCSIZE))
		{
			AirStrucPtr		ac = (AirStrucPtr)transit->Launcher;
			MinAnimData*	madness = (MinAnimData*)ac->Anim;
			ac->fly.pModel->CrashTime = DEADTIMEOUT_RECYCLE;
			madness->IsInvisible = 1;
			madness->itemstate = DEAD;

			transit->Launcher = NULL;

			ac->movecode = AUTO_NOPPILOT;
		}

		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		if ((transit->LaunchTime & 0x04)==0)
		{
			UByte	theArea;
			SLong	groundheight = GetGroundLevel(transit,theArea);
			if (transit->World.Y <= groundheight + 150)
			{
				MinAnimData	*mad = (MinAnimData*)transit->Anim;

				transit->Status.deadtime = true;

				Coords3D	hitpos = transit->World;			
				hitpos.Y = groundheight;						

				if (!mad->IsInvisible)
				{
					DoImpactGround(transit,hitpos,theArea);
					LaunchBigExplosion(transit,world,transit->shape);
				}
				transit->LaunchTime = 0;
			}
			else
			{
			}
		}

		if (transit->LaunchTime)
			MobileMoveDeadAC(transit);
	}
	else
	{
		if (transit->isOwned)
		{
			TransientItemPtr	targ = TransientItemPtr(transit->Target);
		 	if (targ)
			{
				targ->Target = NULL;
				targ->Launcher = NULL;

				transit->Target = NULL;
			}

			transit->isOwned = 0;
		}
		
		if (!transit->Status.deadtime)
		{
			LaunchBigExplosion(transit,world,transit->shape);
			if (desiredFPS <= realFPS)
				LaunchFingers(transit,world);
		}

		AddTransientItemToDeadList(transit);
	}
}

void TransObj::MobileMoveDeadAC(mobileitem* item)
{
	UByte	lwing, rwing, tail, canopy, engine;
 	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(item->shape);
	if (sdptr->AnimDataSize == AIRCRAFTANIM)
	{
		AircraftAnimData*	adptr = (AircraftAnimData *)item->Anim;
		lwing = adptr->LEFTWINGOUT;
		rwing = adptr->RIGHTWINGOUT;
		tail = adptr->TAIL;
		canopy = adptr->CANOPY;
		engine = adptr->ENGINELEFT;
	}
	else
	{
		SimpleAircraftAnimData*	adptr = (SimpleAircraftAnimData *)item->Anim;
		lwing = adptr->LEFTWINGOUT;
		rwing = adptr->RIGHTWINGOUT;
		tail = 32;
		canopy = 0;
		engine = 255;
	}

	SWord PitchIntercept = ANGLES_345Deg - (lwing * 15 + rwing * 15 + tail * 30);
	SWord DesRoll  = 60 * (rwing - lwing);

	if(SWord(PitchIntercept) < SWord(item->pitch)) item->pitch -= Timer_Code.FRAMETIME * 20;
	if(SWord(PitchIntercept) > SWord(item->pitch)) item->pitch += Timer_Code.FRAMETIME * 20;

	SWord deltaroll = DesRoll - item->roll;
	if(deltaroll > 0) item->roll += Timer_Code.FRAMETIME * 50;
	if(deltaroll < 0) item->roll -= Timer_Code.FRAMETIME * 50;

	SWord sin, cos;
	Math_Lib.high_sin_cos(item->roll, sin, cos);
	Float DeltaHdg = Float(sin) * Float(-SWord(item->pitch)) * 2.0 * Float(Timer_Code.FRAMETIME) / (Float(SWord(ANGLES_90Deg)) * 200.0);
	item->hdg += SWord(DeltaHdg);

	if(item->vel_ > 1500000)	item->vel_ -= Timer_Code.FRAMETIME * 200;
	if(item->vel_ < 1500000)	item->vel_ += Timer_Code.FRAMETIME * 200;
	
	Float sin_theta, cos_theta;
	Float sin_hdg,  cos_hdg;
	Math_Lib.high_sin_cos(item->pitch, sin_theta, cos_theta);

	Float theVel = Float(item->vel_);
	item->vel_y = theVel * sin_theta;
	Float velhori = theVel * cos_theta;

	Math_Lib.high_sin_cos (item->hdg, sin_hdg, cos_hdg);
	item->vel_x = velhori * sin_hdg;
	item->vel_z = velhori * cos_hdg;

	ApplyVelocities(item);
}

void*	TransObj::LaunchAircraftFire(mobileitem*	launcher, Coords3D& pos, WorldStuff&	worldptr)
{
	TransientItem*	newitem = NULL;

	if (CheckCommsValid(launcher))
	{
		newitem = LaunchGuidedMissile(launcher,launcher,ShockwaveShape,Math_Lib.rnd(30),MOBILE_FUELFIRE);
		if (newitem)
		{
			SLong	useindex=0;
			SLong	totpoints = SHAPE.GetTotalFuelLaunchers(launcher->shape);
			for (int index=0; index < totpoints; index++)
			{
				Coords3D	holepos;
				SLong		dx,dy,dz;
				SLong		distance;
				float		mindsquared = 100000.*100000.;

				SHAPE.GetFuelPos(launcher,index,holepos,LT_INTFUEL);

				dx = holepos.X - pos.X;
				dy = holepos.Y - pos.Y;
				dz = holepos.Z - pos.Z;

				float	dsquared = DistanceSquared(dx,dy,dz);
				if (dsquared < mindsquared)
				{
					mindsquared = dsquared;
					useindex = index;
				}
			}

			newitem->Target = NULL;
			newitem->TmpLaunchTime = 6000;
			newitem->TransRandom = 10;
			newitem->hdg = (Angles) 0;
			newitem->pitch = (Angles) 300;
			newitem->roll = (Angles) useindex;

			_Miles.PlayLooped(FIL_SFX_FIREBURN_LOOP,launcher);

			AddTransientItemToWorld(newitem,worldptr);
		}
	}

	return newitem;
}

void	TransObj::LaunchBalloonFire(mobileitem*	launcher, WorldStuff&	worldptr)
{
	TransientItem*	newitem;
	SLong			lifetime;

	if (launcher->Status.size == TRANSIENTSIZE)
		lifetime = ((TransientItem*)launcher)->LaunchTime-10;
	else
		lifetime = 6000;

	newitem = LaunchGuidedMissile(launcher,launcher,ShockwaveShape,Math_Lib.rnd(30),MOBILE_FUELFIRE);
	if (newitem)
	{
		SLong	totpoints = SHAPE.GetTotalFuelLaunchers(launcher->shape);

		newitem->TmpLaunchTime = lifetime;
		newitem->TransRandom = 10;
		newitem->hdg = (Angles) totpoints;
		newitem->pitch = (Angles) 250;
		newitem->roll = ANGLES_0Deg;

		_Miles.PlayLooped(FIL_SFX_FIREBURN_LOOP,launcher);

		AddTransientItemToWorld(newitem,worldptr);
	}
}

void	TransObj::LaunchDingyChap(mobileitem* launcher,WorldStuff& worldptr)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(	launcher,
										DingyShape,
										30000,
										MOBILE_STATIONARY);
	if (newitem)
	{
		newitem->World.Y = GetGroundLevel(launcher);
		newitem->TimeOfLaunch -= 6000;

		AddTransientItemToWorld(newitem,worldptr);
	}

}

void TransObj::MobileFuelFire(TransientItemPtr transit, WorldStuff& worldptr)
{

	SLong	timeleft = transit->LaunchTime;
	if (timeleft)
	{
		SWord	frametime = Timer_Code.FRAMETIME;
		if ((transit->LaunchTime-=frametime)<0)
			transit->LaunchTime=0;

		if (transit->TmpLaunchTime && (transit->TmpLaunchTime != 65535))
		{										
			timeleft = transit->TmpLaunchTime;	
			timeleft -= frametime;				
			if (timeleft < 0)					
				timeleft = 0;					
												
			transit->TmpLaunchTime = timeleft;	
		}

		if (!CheckCommsValid(transit->Launcher))
		{
			_Miles.StopSample(FIL_SFX_FIREBURN_LOOP,transit->Launcher);

			transit->LaunchTime = transit->TmpLaunchTime = 0;

			if (transit->Target && (transit->Target->Status.size == TRANSIENTSIZE))
			{
				TransientItemPtr	targ = TransientItemPtr(transit->Target);
				targ->Target = NULL;
				targ->isOwned = 0;

				transit->Target = NULL;
			}

			AddTransientItemToDeadList(transit);
		}
	}
	else
	{
		if (transit->Launcher)
		{
			mobileitem*	parent = (mobileitem*) transit->Launcher;

			if (	(parent->movecode == MOBILE_NOPPILOT)	
				||	(parent->movecode == AUTO_RESURRECT)	
				||	(transit->TmpLaunchTime==0)				)
			{
				if (transit->World.Y <= (GetGroundLevel(transit) + 1000))
					LaunchFire(parent,worldptr);

					_Miles.StopSample(FIL_SFX_FIREBURN_LOOP,parent);

				if (transit->Target && (transit->Target->Status.size == TRANSIENTSIZE))
				{
					TransientItemPtr	targ = TransientItemPtr(transit->Target);
					targ->Target = NULL;
					targ->isOwned = 0;

					transit->Target = NULL;
				}

				AddTransientItemToDeadList(transit);
			}
			else
			{
				bool	drawit = false;
				ULong	nextlaunch = transit->TransRandom;
				if (View_Point)
				{
					SLong	deltax = parent->World.X - View_Point->World.X;
					SLong	deltay = parent->World.Y - View_Point->World.Y;
					SLong	deltaz = parent->World.Z - View_Point->World.Z;
					float	dsquared = DistanceSquared(deltax,deltay,deltaz);

					if (dsquared < (100000.*100000.))
					{
						drawit = true;
						dsquared /= (100000.*100000.);

						nextlaunch = fastMath.DoubleToULong(Float(10.+(75.*dsquared)));
					}
				}

				if (drawit)
				{
					Coords3D	holepos;
					SLong		nopoints = transit->hdg;
					SLong		usepoint = transit->roll;
					SWord		theShape = FireballShape;
					SLong		maxlife = transit->pitch;

					if (parent->Status.size != AIRSTRUCSIZE)
						theShape += Math_Lib.rnd(3);

					maxlife = maxlife>>1;
					maxlife += Math_Lib.rnd(maxlife);

					transit->LaunchTime = Math_Lib.rnd(nextlaunch);

					if (nopoints)
						usepoint = Math_Lib.rnd(nopoints);
					 
					SHAPE.GetFuelPos(parent,usepoint,holepos,LT_INTFUEL);

					TransientItemPtr	newitem;
					newitem = SimplifiedSpriteLaunch(	parent,
														(ShapeNum)theShape,
														maxlife,
														MOBILE_FIRESMOKE);

					if (newitem)
					{
						SLong	vel = 150 + Math_Lib.rnd(150);
						newitem->pitch = Angles(ANGLES_30Deg+Math_Lib.rnd(ANGLES_30Deg));
						newitem->vel_ = vel*1000;
						newitem->hdg = (Angles)Math_Lib.rnd(ANGLES_180Deg)+parent->hdg;

						newitem->CalcVels();

						newitem->World = holepos;
						newitem->TimeOfLaunch -= 6000;

						AddTransientItemToWorld(newitem,worldptr);
					}
				}
			}
		}
		else
		{
			if (transit->Target && (transit->Target->Status.size == TRANSIENTSIZE))
			{
				TransientItemPtr	targ = TransientItemPtr(transit->Target);
				targ->Target = NULL;
				targ->isOwned = 0;

				transit->Target = NULL;
			}

			AddTransientItemToDeadList(transit);
		}
	}
}

void	TransObj::LaunchFireLick(mobileitem*	launcher, Coords3D&	pos, WorldStuff& worldptr)
{
	TransientItemPtr	newitem;
	newitem = SimplifiedSpriteLaunch(	launcher,
										SMKBG4,
										20,
										MOBILE_FIRESMOKE);

	if (newitem)
	{
		newitem->vel_x = launcher->vel_x;
		newitem->vel_y = launcher->vel_y;
		newitem->vel_z = launcher->vel_z;

		newitem->World = pos;
		newitem->TimeOfLaunch -= 6000;

		AddTransientItemToWorld(newitem,worldptr);
	}
}

void TransObj::MobileSmokeBlob(TransientItemPtr transit,WorldStuff& world)
{
	SLong	timeleft = transit->LaunchTime;
	if (timeleft)
	{
		Float	vx = Float(transit->vel_x);
		Float	vy = Float(transit->vel_y);
		Float	vz = Float(transit->vel_z);
		Float	temp;
		Float	frametime = Float(Timer_Code.FRAMETIME);
		Float	realdrag = frametime * 0.00000001;

		temp = vx*vx*realdrag;
		if (transit->vel_x > 0)
			temp *= -1.;

		vx += temp;

		temp = vy*vy*realdrag;
		if (transit->vel_y > 0)
			temp *= -1.;

		vy += temp;

		temp = vz*vz*realdrag;
		if (transit->vel_z > 0)
			temp *= -1.;

		vz += temp;

		transit->vel_x = vx;
		transit->vel_y = vy;
		transit->vel_z = vz;
		
		frametime *= 0.0001;

		transit->World.X += SLong(vx*frametime);
		transit->World.Y += SLong(vy*frametime);
		transit->World.Z += SLong(vz*frametime);
		transit->uniqueID.changed = TRUE;

		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		AddWindDrift(transit);
	}
	else
		AddTransientItemToDeadList(transit);
}

void TransObj::MobileDeadBalloon(TransientItemPtr transit,WorldStuff& world)
{
	SLong	timeleft = transit->LaunchTime;
	if (timeleft)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		if (!transit->TransRandom)
		{
			transit->vel_y -= 250 * Timer_Code.FRAMETIME;

			ApplyVelocities(transit);
			AddWindDrift(transit);

			SWord	thePitch = transit->pitch;
			
			thePitch -= ANGLES_1Deg;
			if (thePitch < -SWord(ANGLES_45Deg))
				thePitch = -ANGLES_45Deg;

			transit->pitch = (Angles)thePitch;

			if ((transit->LaunchTime & 0x04)==0)
			{
				UByte	theArea;
				SLong	groundheight = GetGroundLevel(transit,theArea);

				if (transit->World.Y <= groundheight)
				{
					BalloonAnimData*	adptr = (BalloonAnimData*)transit->Anim;
					adptr->animclock = 0;
					adptr->morphframe = 0;

					transit->TransRandom = 1;
					transit->LaunchTime += 300;

					switch (theArea)
					{
					case AT_sea:
					case AT_stream:
						_Miles.PlayOnce(FIL_SFX_RICOCHET_WATER1,transit);
						LaunchSplashSmall((mobileitem*)transit,world);
						break;
					default:
						_Miles.PlayOnce(FIL_SFX_PARACHUTE_LAND_GROUND,transit);
						LaunchDustRing(transit,world);
						break;
					}
				}
			}
		}
	}
	else
	{
		transit->isOwned = 0;
		AddTransientItemToDeadList(transit);
	}
}

void	TransObj::LaunchDeadBalloon(ShapeNum theShape, Coords3D& pos, WorldStuff&	worldptr)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(	Persons2::PlayerSeenAC,
										theShape,
										3000,
										MOBILE_DEADBALLOON		);
	if (newitem)
	{
		newitem->Launcher = NULL;
		newitem->World = pos;
		newitem->isOwned = 1;

		AddTransientItemToWorld(newitem,worldptr);

		LaunchBalloonFire(newitem,worldptr);
	}
}

void	TransientItem::BombPitch()
{
	SLong	timeleft = TmpLaunchTime - LaunchTime;
	if (timeleft > 0)
	{
		Float	sin_ang, cos_ang;
		SWord	fakeangle = timeleft*950;
		Math_Lib.high_sin_cos((ANGLES)(Angles)fakeangle, sin_ang, cos_ang);

		Float deltapitch = -1000.0 * Float(TimerCode::FRAMETIME) * sin_ang;
		deltapitch *= 1.0 - (Float(timeleft) * 0.002);
		pitch += SWord(deltapitch);

		if (timeleft > 500)
			TmpLaunchTime = 0;
	}
	else
	{
		float	vx = float(vel_x);
		float	vz = float(vel_z);
		float	totvel;
		Float	velhori,vely;
		Float	sin_ang,cos_ang;

		vx *= vx;
		vz *= vz;

		totvel = vx+vz;
			
		velhori = fastMath.FastInvSqrt(totvel);
		vely = Float(vel_y) * velhori;

		Math_Lib.high_sin_cos(pitch,sin_ang,cos_ang);

		if (sin_ang > (cos_ang*vely))
			pitch -= (Angles)Timer_Code.FRAMETIME*10;
		else
			pitch += (Angles)Timer_Code.FRAMETIME*10;
	}
}

void	TransObj::LaunchACTransient(mobileitem*	launcher, ShapeNum theShape, WorldStuff& worldptr)
{
	TransientItem*	newitem;
	newitem = LaunchUnguidedMissile(	launcher,				
										theShape,
										3000,
										MOBILE_DEADAC	);

	if (newitem)
	{
		AircraftAnimData*	adptr = (AircraftAnimData*)launcher->Anim;
		if (adptr->OTHER == 255)
			adptr->OTHER = 254;

		SHAPE.ACtoSAG((AirStrucPtr)*launcher,newitem->Anim);

		adptr->itemstate = DEAD;

		if (	View_Object
			&&	(launcher==View_Object->trackeditem2)	)
			newitem->LaunchTime += 3000;

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::DoRaidAlert(UWord	uniqueid)
{
	SLong			sector_no;
	ItemPtr			tmpitemptr;
	ItemPtr			firstitemptr;
	UniqueIDBand	uidband;
	Coords3D		location;
	WorldStuff*		worldptr = mobileitem::currworld;
	MinAnimData*	mad;
	mobileitem*		mitem;
	SLong			noSirens = 4;

	sector_no = -1;
	while (worldptr->NextItem(sector_no,tmpitemptr))
	{
		if (tmpitemptr->SGT == uniqueid)
		{
			if (tmpitemptr->Status.size >= MOBILESIZE)
			{
				mad = (MinAnimData*)tmpitemptr->Anim;
				if (	!mad->IsInvisible
					&&	(mad->itemstate != DEAD)	)
				{
					mitem = (mobileitem*)tmpitemptr;
					uidband = Persons2::getbandfromUID((UniqueID)tmpitemptr->uniqueID.count);
					switch (uidband)
					{
						case BlokeBAND:
						{
							bool	chicken = false;

							firstitemptr = worldptr->getfirstitem(UWord(sector_no));
							if (!SHAPE.SafestPlace(firstitemptr,tmpitemptr,location))
								chicken = true;

							PointBloke(mitem,location,chicken);

							mitem->movecode = GROUND_BLOKEFREAK;
							FormationItemPtr(mitem)->manoeuvretime = 50;
						}
						break;
						case EmergencyVehicleBAND:
						case GermMobileBAND:
						case BritMobileBAND:
						{
							mitem->movecode = GROUND_HALTTRUCK;
							if (mitem->Status.size == FORMATIONSIZE)
							{
								FormationItem* fitem = (FormationItem*)mitem;
								fitem->manoeuvretime = 100 + Math_Lib.rnd(150);
							}
						}
						break;
					}
				}
			}
			else
			{
				if (noSirens)
				{
					_Miles.PlayOnce(FIL_SFX_DISTANT_ALARM3,tmpitemptr);
					noSirens--;
				}
			}
		}
	}
}

void	TransObj::DoRaidEnd(UWord			uniqueid)
{
	SLong			sector_no;
	ItemPtr			tmpitemptr;
	ItemPtr			firstitemptr;
	UniqueIDBand	uidband;
	Coords3D		location;
	WorldStuff*		worldptr = mobileitem::currworld;
	MinAnimData*	mad;
	mobileitem*		mitem;


	sector_no = -1;
	while (worldptr->NextItem(sector_no,tmpitemptr))
	{
		if (tmpitemptr->SGT == uniqueid)
		{
			if (tmpitemptr->Status.size >= MOBILESIZE)
			{
				mad = (MinAnimData*)tmpitemptr->Anim;
				if (mad->itemstate != DEAD)
				{
					mitem = (mobileitem*)tmpitemptr;

					uidband = Persons2::getbandfromUID((UniqueID)tmpitemptr->uniqueID.count);
					switch (uidband)
					{
						case BlokeBAND:
						{

							mad->IsInvisible = 0;
							mitem->movecode = GROUND_BLOKE;
							if (mitem->Status.size == FORMATIONSIZE)
							{
								FormationItem* fitem = (FormationItem*)mitem;
								fitem->manoeuvretime = 500 + Math_Lib.rnd(500);
							}
							mitem->World.Y = GetGroundLevel(mitem);
						}
						break;
						case EmergencyVehicleBAND:
						{
							mitem->movecode = GROUND_TAXI;
							if (mitem->Status.size == FORMATIONSIZE)
							{
								FormationItem* fitem = (FormationItem*)mitem;
								fitem->manoeuvretime = Math_Lib.rnd(500);
							}
						}
						break;
						case GermMobileBAND:
						case BritMobileBAND:
						{
							mitem->movecode = GROUND_TAXI;
							if (mitem->Status.size == FORMATIONSIZE)
							{
								FormationItem* fitem = (FormationItem*)mitem;
								fitem->manoeuvretime = 30000 + Math_Lib.rnd(30000);
							}
						}
						break;
					}
				}
			}
		}
	}
}

void	TransObj::LaunchBloke(ItemPtr	launcher, Coords3D&	destpos, bool mental, WorldStuff&	world)
{
	bool	lowpriority = false;
	if (desiredFPS > realFPS)
		lowpriority = true;

	TransientItem*	newitem;
	SLong			randindex;

	newitem = LaunchUnguidedMissile((mobileitem*)launcher,
									launcher->shape,
									LIFETIME_TROOP,
									MOBILE_TROOP,
									TRUE);
	if (newitem)
	{
		PointBloke(newitem,destpos,mental);

		newitem->TransRandom = 50;

		if (lowpriority)
			newitem->TimeOfLaunch -= 3000;

		newitem->Target = launcher;

		AddTransientItemToWorld(newitem, world);
	}
}

void	TransObj::LaunchACRicochet(mobileitem* launcher,WorldStuff& worldptr)
{
#ifdef	_SOUND_TEST_
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(	launcher,
										BALLON,
										60000,MOBILE_STATIONARY);
	if (newitem)
	{
		newitem->TransRandom = 1000;

		AddTransientItemToWorld(newitem, worldptr);
	}
#else
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(	launcher,
										SPARK,
										4,MOBILE_STATIONARY);
	if (newitem)
	{
		UWord	random = Math_Lib.rnd();

		AddTransientItemToWorld(newitem, worldptr);
		if (random > 32767)
		{
			random -= 32768;
			if (random > 16383)
			{
				random -= 16384;

				random *= 4;
				random >>= 14;

				newitem = SimplifiedSpriteLaunch(	launcher,
													RICSPK,
													4,
													MOBILE_STATIONARY	);
				if (newitem)
				{
					DebrisAnimData*	adptr = (DebrisAnimData*) newitem->Anim;
					adptr->frameno = random;

					AddTransientItemToWorld(newitem, worldptr);
				}
			}
			else
			{
				newitem = SimplifiedSpriteLaunch(	launcher,
													SMKPFF,
													100,
													MOBILE_STATIONARY	);
				if (newitem)
					AddTransientItemToWorld(newitem, worldptr);

				if (random < 2048)
				{
					random *= 6;
					random >>= 11;

					LaunchDebris(launcher,ACBTS0,4,random,worldptr);
				}
			}
		}
	}
#endif
}

void TransObj::MobilePAC(TransientItemPtr transit,WorldStuff& worldptr)
{
	int timeleft=transit->LaunchTime;
	if (timeleft>0)
	{
		if ((transit->LaunchTime-=Timer_Code.FRAMETIME)<0)
			transit->LaunchTime=0;

		if ((transit->LaunchTime & 0x04)==0)
		{
			Coords3D hitcoords;
			SLong	groundheight;
			UByte	theArea;

			groundheight = GetGroundLevel(transit,theArea);

			if (transit->World.Y<=groundheight)
			{
				transit->World.Y = groundheight;
				transit->LaunchTime = 0;

				if (!transit->TransRandom)
				{
					SLandLight lightDef;
					lightDef.pos=transit->World;
					lightDef.color.r=0xFF00;
					lightDef.color.g=0xFF00;
					lightDef.color.b=0xFF00;
					lightDef.timer=50;
					lightDef.range=25000;

					LaunchSmallFlash(transit,worldptr);
				}
				else
					LaunchDustRing(transit,worldptr);
			}
			else
			{
				if (transit->TransRandom == 1)
					BoxCol::NineSectorColAircraft(transit);
			}
		}

		if (transit->LaunchTime>0)
		{
			if (!transit->TransRandom)
				GAndFriction(transit,0);
			else
				GAndFriction(transit,2000);
		}
	}
	else
	{
		if (transit->TransRandom)
			AddTransientItemToDeadList(transit);
		else
		{
			MinAnimData*	mad = (MinAnimData*) transit->Anim;
			mad->itemstate = ALIVE;

			transit->pitch = ANGLES_0Deg;
			transit->LaunchTime = 1000;
			transit->TransRandom = 1;
		}
	}
}

void	TransObj::LaunchEngineStartup(mobileitem* launcher,WorldStuff& worldptr, bool isPacket)
{
	if (	((launcher->vel_ < VEL_10MPH) || isPacket)
		&&	(SHAPESTUFF.GetShapeScale(SHAPESTUFF.GetShapePtr(launcher->shape))!=SHP_GRP)	)
	{
		TransientItem*	newitem;

		newitem = SimplifiedSpriteLaunch(	launcher,
											EMPTY,
											100,MOBILE_ENGINESTART);
		if (newitem)
		{
			if (	(launcher == Persons2::PlayerSeenAC)
				&&	(_Replay.Record || _DPlay.Implemented)
				&&	!isPacket								)
				_DPlay.NewEngineAnimPacket();

			newitem->TransRandom = 0;
			AddTransientItemToWorld(newitem, worldptr);
		}

		_Miles.PlayOnce(FIL_SFX_STARTER_ELECTRIC_FIRE,launcher);
	}
}

void	TransObj::LaunchEmergencyDudes(mobileitem* launcher, Coords3D& worldPos,WorldStuff& worldptr)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(	launcher,
										BLOKE,
										6000,MOBILE_STATIONARY);
	if (newitem)
	{
		SLong	dx = worldPos.X - launcher->World.X;
		SLong	dz = worldPos.Z - launcher->World.Z;
		Float	distance,sinAng,cosAng;
		SWord	hdg;
		SLong	newx,newz;
		UByte	theArea;

		distance = Float(fastMath.FastSqrt(float(dx*dx+dz*dz)));

		hdg = Math_Lib.HighArcTan(dz,dx);

		Math_Lib.high_sin_cos(Angles(hdg),sinAng,cosAng);

		fastMath.FloatToInt(&newx,float(sinAng*distance));
		fastMath.FloatToInt(&newz,float(cosAng*distance));

		newitem->World.X += newx;
		newitem->World.Z += newz;
		newitem->World.Y = GetGroundLevel(newitem,theArea);
		newitem->hdg = Angles(hdg);

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::RaidAlert(ItemPtr	raiditem)
{
	if (raiditem)
		NewRaid(raiditem->uniqueID.count,60000);
}

void	TransObj::NewRaid(UWord	uid, SLong raidendtime)
{
	if (uid)
	{
		SLong index; for (index=0; index < raidCount; index++)
		{
			if (raidList[index].uid == uid)
				break;
		}

		if (	(index == raidCount)
			&&	(index < 32)		)
		{
			DoRaidAlert(uid);

			raidList[index].uid = uid;
			raidList[index].timeout = raidendtime;

			raidCount++;
		}
	}
}

void	TransObj::RaidEnd(ItemPtr	raiditem)
{
	if (raiditem)
	{
		SLong	index;
		UWord	uid = raiditem->uniqueID.count;

		for (index=0; index < raidCount; index++)
		{
			if (raidList[index].uid == uid)
			{
				raidList[index].timeout = 3000;
				break;
			}
		}
	}
}

void	TransObj::UpdateRaids()
{
	SLong	index;
	SLong	newCount = 0;

	for (index=0; index < raidCount; index++)
	{
		raidList[index].timeout -= Timer_Code.FRAMETIME;
		if (raidList[index].timeout <= 0)
			DoRaidEnd(raidList[index].uid);
		else
		{
			if (newCount != index)
				raidList[newCount] = raidList[index];

			newCount++;
		}
	}

	raidCount = newCount;
}

bool	TransObj::ClearPath(Coords3D&	eye, Coords3D& target, Coords3D& object, SLong radius)
{
	Float	et_x, et_y, et_z;
	Float	eo_x, eo_y, eo_z;
	Float	to_x, to_y, to_z;
	Float	radiussquared = Float(radius*radius);
	Float	det, deo, ratio, dto;

	et_x = target.X - eye.X;
	et_y = target.Y - eye.Y;
	et_z = target.Z - eye.Z;

	eo_x = object.X - eye.X;
	eo_y = object.Y - eye.Y;
	eo_z = object.Z - eye.Z;

	det = et_x*et_x + et_y*et_y + et_z*et_z;
	deo = eo_x*eo_x + eo_y*eo_y + eo_z*eo_z;

	ratio = deo / det;

	et_x *= ratio;
	et_y *= ratio;
	et_z *= ratio;

	et_x += Float(eye.X);
	et_y += Float(eye.Y);
	et_z += Float(eye.Z);

	to_x = Float(target.X) - et_x;
	to_y = Float(target.Y) - et_y;
	to_z = Float(target.Z) - et_z;

	dto = to_x*to_x + to_y*to_y + to_z*to_z;

	if (dto > radiussquared)
		return true;

	return false;
}

void	TransObj::BirdCentralControl(ItemPtr	launcher, ShapeNum launchershape, SLong groupindex, WorldStuff& worldptr)
{
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(launchershape);
	if (sdptr->AnimDataSize == BIRDLAUNCHERANIM)
	{
		MyGroundVector			pos;
		ShapeNum				shapehit;
		UWord					ghdg;
		BirdLauncherAnimData* 	adptr;
		
		adptr = (BirdLauncherAnimData*) SHAPE.GetGroupItemAnimHdg(launcher,shapehit,groupindex,&pos,ghdg);
		if (	!adptr->IsInvisible
			&&	(adptr->itemstate != DEAD)
			&&	adptr->isPregnant			)
		{
			adptr->isPregnant = 0;

			LaunchBirds((mobileitem*)launcher,launcher->World,ShapeNum(adptr->theShape),8,worldptr);
		}
	}
}

void	TransObj::ControlDummyBloke(ItemPtr	theItem)
{
	TroopAnimData* adptr = (TroopAnimData*)theItem->Anim;
	UWord	randfactor = Math_Lib.rnd();
	if (randfactor > 49152)
	{
		if (adptr->hasfriend)
		{
			if (Anim_Control.Finished(theItem,ANIMATION_TALK) || Anim_Control.NeverStarted(theItem,ANIMATION_TALK))
				Anim_Control.SetPlayerAnim(theItem,ANIMATION_TALK);
		}
		else
		{
			if (!adptr->nofriends && (randfactor > 64512))
			{
			}
			else
			{
				if (Anim_Control.Finished(theItem,ANIMATION_BORED) || Anim_Control.NeverStarted(theItem,ANIMATION_BORED))
					Anim_Control.SetPlayerAnim(theItem,ANIMATION_BORED);
			}
		}
	}
}

void	TransObj::LaunchExplodePuff(mobileitem*	launcher, SLong height, ShapeNum theShape, SLong lifetime, WorldStuff& world)
{
	if (	(realFPS > desiredFPS)					
		&&	(Math_Lib.rnd() > 32767)				)
	{
		Coords3D	pos = launcher->World;
		pos.Y += height;

		LaunchSmokePuff2(launcher,pos,theShape,NULL,0,50*1000,0,lifetime,lifetime,world);
	}
}

void	TransObj::MoveBlokeWithBrain(mobileitem* transit, UWord& timer)
{
	TroopAnimData*	adptr = (TroopAnimData*) transit->Anim;
	UWord			voxrand = Math_Lib.rnd();
	SWord			timedist;

	timedist = SWord(timer);
	timedist -= Timer_Code.FRAMETIME;
	if (timedist < 0)
	{
		timer = 50;

		if (adptr->homing)
		{
			SLong	dx, dy, dz;
			SLong	distance;
			SWord	hdg2;					
			SWord	newhdg;
			SWord	thehdg;

			dx = adptr->xpos - transit->World.X;
			dy = adptr->ypos - transit->World.Y;
			dz = adptr->zpos - transit->World.Z;

			distance = Math_Lib.distance3d(dx,dy,dz);
			thehdg = Math_Lib.arctan(dx,dz);

			if (adptr->oncourse == FALSE)
			{
				hdg2 = transit->hdg;				
				newhdg = (thehdg - hdg2) >> 1;

				if (newhdg == 0)
				{
					adptr->oncourse = TRUE;
					transit->hdg = Angles(thehdg);
				}
				else
				{
					hdg2 += newhdg;
					transit->hdg = Angles(hdg2);
				}
			}

			if (distance < 100)
			{
				if (transit->Status.size == TRANSIENTSIZE)
					TransientItemPtr(transit)->LaunchTime = 0;
				else
					transit->movecode = AUTO_NOPPILOT;
			}
		}
		else
		{
			transit->hdg = (Angles) (transit->hdg + Math_Lib.rnd(ANGLES_10Deg) - ANGLES_5Deg);
			timer += ((50*voxrand)>>16);
		}
		
		Float	sin_ang, cos_ang;
		Float	theVel = Float(transit->vel_);
		Math_Lib.high_sin_cos(transit->hdg, sin_ang, cos_ang);
		fastMath.FloatToInt(&transit->vel_x,float(theVel * sin_ang));
		fastMath.FloatToInt(&transit->vel_z,float(theVel * cos_ang));
	}
	else
		timer = UWord(timedist);

	if (voxrand > 65000)
	{
		voxrand = ((65536 - voxrand)*3)/536;
		if ((((adptr->BITSOFFFLAGS>>BF_ONFIRE)&0x01))!=0)
			_Miles.PlayOnce((FileNum)(FIL_SFX_YELP1 + voxrand),transit,48,FIL_SFX_YELP1,FIL_SFX_YELP4);
	}

	ApplyVelocities(transit);

	transit->pitch = ANGLES_0Deg;

	if ((timedist & 0x04)==0)
		transit->World.Y = GetGroundLevel(transit);
}

void	TransObj::PointBloke(mobileitem*	launcher, Coords3D&	destpos, bool mental)
{
	TroopAnimData*	adptr = (TroopAnimData*) launcher->Anim;
	tAnimation		theAnim;
	UWord			randval = Math_Lib.rnd();

	adptr->oncourse = FALSE;
	adptr->homing = FALSE;
	if (!mental)
	{
		adptr->xpos = destpos.X;								
		adptr->ypos = destpos.Y;
		adptr->zpos = destpos.Z;

		if (Math_Lib.rnd()<60000)
		{
			theAnim = ANIMATION_RUN;
			adptr->homing = TRUE;
		}
		else
		{
			launcher->hdg = Angles(randval);
			theAnim = ANIMATION_RUNCHICKEN;
		}
	}
	else
	{
		launcher->hdg = Angles(randval);
		theAnim = ANIMATION_RUNCHICKEN;
	}

	Anim_Control.SetPlayerAnim(launcher,theAnim);

	Float		vel = 60000. + (Float(randval)*0.457763671875);

	launcher->vel_y = 0;

	Float sin_ang, cos_ang;
	Math_Lib.high_sin_cos(launcher->hdg, sin_ang, cos_ang);
	launcher->vel_x = vel * sin_ang;
	launcher->vel_z = vel * cos_ang;
	launcher->vel_ = vel;
}

void	TransObj::LaunchBlowCanopy(mobileitem* launcher, WorldStuff& worldptr)
{
	if (launcher->Status.size == AIRSTRUCSIZE)
	{
		ShapeDescPtr sdptr = SHAPESTUFF.GetShapePtr(launcher->shape);
		if (sdptr->AnimDataSize == AIRCRAFTANIM)
		{
			AircraftAnimData* adptr = (AircraftAnimData*) launcher->Anim;
			if (adptr->CANOPY != BS_DEAD)
			{
				TransientItemPtr	newitem=LaunchUnguidedMissile(launcher,launcher->shape,75,MOBILE_GANDF);
				if (newitem)
				{
					newitem->Anim.SetItemState(DEAD);

					SetBitsOff(launcher->shape,launcher->Anim,newitem->Anim,&adptr->CANOPY-&launcher->Anim);

					AddTransientItemToWorld(newitem, worldptr);

				}
			}
		}
	}
}

void	TransObj::EjectParachutist(mobileitem*	launcher, UWord& blokesleft, UWord totblokes, WorldStuff& world)
{
	Coords3D	pos;
	SWord		relypos;
	bool		trackthis = false;

	SHAPE.GetPilotPos(launcher,totblokes-blokesleft,pos,relypos);

	blokesleft--;
	if (blokesleft == (totblokes>>1))
		trackthis = true;

	LaunchParachute(launcher,pos,relypos,world,trackthis);
}

void	TransObj::LaunchTurbulance(mobileitem* launcher,UByte strength,WorldStuff& worldptr)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(	launcher,
										TURB,
										54,MOBILE_DODAMAGE);
	if (newitem)
	{
		if (launcher->Status.size == TRANSIENTSIZE)	
			newitem->Launcher = ((TransientItem*)launcher)->Launcher;

		MissileAnimData*	adptr = (MissileAnimData*) newitem->Anim;
 		adptr->hitstrength = strength;				

		newitem->isArmed = 1;					

		AddTransientItemToWorld(newitem, worldptr);
	}
}

inline	bool	TransObj::CheckCommsValid(const ItemPtr	theItem)
{
	if (theItem && (theItem->Status.size >= MOBILESIZE))
	{
		if (_DPlay.Implemented && MobileItemPtr(theItem)->movecode == AUTO_FOLLOWWP)
			return false;

		if (MobileItemPtr(theItem)->movecode == AUTO_RESURRECT)
			return false;

		return true;
	}

	return false;
}

void	TransObj::LaunchHitGrass(mobileitem* launcher, const SLong& gheight, WorldStuff& worldptr)
{
	TransientItem*	newitem;

	newitem = SimplifiedSpriteLaunch(	launcher,
										SmallScatFireShape,
										100*60,MOBILE_STATIONARY);
	if (newitem)
	{
		newitem->World.Y = gheight;

		AddTransientItemToWorld(newitem, worldptr);
	}
}

void	TransObj::MobileBomb1stFrame(TransientItemPtr transit,WorldStuff& world)
{
	transit->movecode = MOBILE_BOMBDROP;

	if (	(transit->TimeOfLaunch != View_Object->TimeOfDay())
		||	_Replay.Playback	)
		MobileBombDrop(transit,world);
}

void	TransObj::SetTotalAmmo(AirStrucPtr	ac)
{
	if (ac==Manual_Pilot.ControlledAC2)
	{
		int	currentweapon = ac->weap.weapontype & LT_MASK;
		if (currentweapon != LT_BOMB)
		{
			PolyPitAnimData*	adptr = (PolyPitAnimData*)ac->Anim;
			int					othercurrentweapon = currentweapon;
			int					totalammo = 0;
			int					cannonammo = 0;

			if (currentweapon == LT_ANYWEAPON)
			{
				currentweapon = LT_BULLET;
				othercurrentweapon = LT_CANNON;
			}

			WeapAnimData*	weapon = adptr->weaponlaunchers;
			for (int index=0; index < adptr->nolaunchers; index++)
			{
				if (weapon)
				{
					if (	((weapon->LauncherType & LT_MASK) == currentweapon)
						||	((weapon->LauncherType & LT_MASK) == othercurrentweapon)	)
						totalammo+= weapon->LoadedStores;

					if ((weapon->LauncherType&LT_MASK)==LT_CANNON)
						cannonammo += weapon->LoadedStores;

					weapon++;
				}
			}

			adptr->actotalammoleft = totalammo;

			adptr->accannonammoleft = cannonammo;
		}
	}
}

void	TransObj::ReloadBomb(AirStrucPtr ac)
{
	MoveGunAnimData*	adptr = (MoveGunAnimData*) ac->Anim;
	WeapAnimData*	weapon;
	int				index;

	if (ac->classtype->aerobaticfactor != AEROBATIC_LOW)
	{
		weapon = adptr->weaponlaunchers;									
		for (index=0; index < adptr->nolaunchers; index++)					
		{
			if (weapon)														
			{
				if ((weapon->LauncherType&LT_MASK) == LT_BOMB)
					weapon->LoadedStores = weapon->Stores;

				weapon++;
			}
		}
	}
}

void	TransObj::ClearGunFlash(const ItemPtr	shooter)
{
	if (shooter)
	{
		ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(shooter->shape);
		if (sdptr->AnimDataSize == AIRCRAFTANIM)
		{
			AircraftAnimData*	adptr = (AircraftAnimData*)shooter->Anim;

			adptr->gunshooting = adptr->cannonshooting = 0;
		}
	}
}

#include <execinfo.h>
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
	#define F_COMMON
	#define F_GRAFIX
	#define F_BATTLE
#include	"FILES.G"
#if defined(BOB_LINUX)
class	ViewPoint;
#endif
#include	"WORLDINC.H"
#include	"AI.H"
#include	"MYERROR.H"
#include	"MYMATH.H"
#include	"LANDSCAP.H"
#include	"RANGES.H"
#include	"PLANETYP.H"
#include	"MYTIME.H"
#include	"FLYMODEL.H"
#include	"PERSONS2.H"
#include	"SAVEGAME.H"
#include	"MILES.H"
#include	"3DINSTR.H"
#include	"WINMOVE.H"
#include "RCHATTER.H"
#include	"REPLAY.H"
#include	"OVERLAY.H"
#include	"GRID.H"
#include	"FILEMAN.H"
#include	"SHAPES.H"
#include	"IMPACT.H"
#if defined(BOB_LINUX)
#include	"3DCOM.H"
#include	"ANIMDATA.H"
#include	"MODEL.H"
#include	"ACMMODEL.H"
#include	"TRANSITE.H"
#include	"MISSMAN2.H"
#include	"GLOBREFS.H"
#include	"bob_period_cumulus.h"
#endif

ArtInt	Art_Int;
AirStrucPtr	ArtInt::ACArray[ACARRAYSIZE]={0};
AirStrucPtr	ArtInt::MemberList[MEMBERLISTSIZE];
float		ArtInt::Dist2List[MEMBERLISTSIZE];

AirStrucPtr	ArtInt::CollideCheckList[COLLIDECHECKLISTSIZE];
AirStrucPtr	ArtInt::CollideAgainstList[COLLIDEAGAINSTLISTSIZE];

int		ArtInt::GroundVisible(Coords3D& trg, int* failedspotter)
{	
	*failedspotter=UID_NULL;
#if BOB_LINUX
	if (getenv("BOB_TRACE_GROUNDVIS")) {
		static long calls=0, oob=0; calls++;
		bool bad = (!&trg || trg.X < 0 || trg.X > 8*8*8*256*512 || trg.Z < 0 || trg.Z > 8*8*8*256*512);
		if (bad) oob++;
		if (calls == 1 || calls % 200 == 0)
			fprintf(stderr,"[groundvis] call %ld: trg=(%.0f,%.0f,%.0f) out-of-bounds=%ld/%ld "
			               "(limit=%d)\n", calls, (double)trg.X,(double)trg.Y,(double)trg.Z,
			        oob, calls, 8*8*8*256*512), fflush(stderr);
	}
#endif
	if ( !&trg || trg.X < 0 || trg.X > 8*8*8*256*512 || trg.Z < 0 || trg.Z > 8*8*8*256*512)
		return 0;
	Grid_Base* radarGrid = (Grid_Base*) Grid_Base::gridfiles[Grid_Base::GF_RADAR].getdata();

	int v = radarGrid->getWorld( trg.X, trg.Z );
#if BOB_LINUX
	if (getenv("BOB_TRACE_GROUNDVIS")) {
		static long n=0, v0=0, v1=0, vlow=0, vhigh=0; static bool gridnull=false;
		n++;
		if (v==0) v0++; else if (v==1) v1++; else if (v<32) vlow++; else vhigh++;
		if (!gridnull && !radarGrid) { gridnull=true;
			fprintf(stderr,"[groundvis] THE RADAR GRID POINTER IS NULL\n"); fflush(stderr); }
		if (n==1 || n % 200 == 0)
			fprintf(stderr,"[groundvis] grid values over %ld calls: v=0 spotter-corps:%ld  "
			               "v=1 uncovered:%ld  v<32 low-radar:%ld  v>=32 high-radar:%ld\n",
			        n,v0,v1,vlow,vhigh), fflush(stderr);
	}
#endif
	switch (v)
	{
	case 0:
	{
		UByte prob =0;

#pragma warnmsg ("ground spotting AI: make work with multiple cloud layers, at correct heights" )
		if ( trg.Y > FT_5000 )
		{
			Grid_Long* colD = (Grid_Long*) Grid_Base::gridfiles[Grid_Base::GF_CLOUDLAYER0].getdata();
			prob = colD->getWorld( trg.X, trg.Z );
		}
		*failedspotter=IllegalBAND;
		if (Math_Lib.rnd(255) > prob)	
			return IllegalBAND;
		else						
			return 0;
		break;
	}
	case 1:
		return 0;
		break;
	default:
		if ( v<32 )
		{
			int uid = v + CLRadarBAND - 1;
			*failedspotter=uid;
			if ( trg.Y < FT_5000 )
			{
				ItemBase* myitem = Persons2::ConvertPtrUID((UniqueID) uid);
				if (!myitem)
					assert(myitem,": See Jon");
				if (myitem->Status.deaded == TRUE )
				{
					return 0;
				}
				else
					return uid; 
			}
			else
				return 0;
		} else
		{
			int origv = v;
			int uid = v>>4;
			uid += CHRadarBAND+1;
			v&=15;
			v+=4;
			int bandbase = (v*FT_1000);
			if ( trg.Y > bandbase )
			{
				ItemBase* myitem = Persons2::ConvertPtrUID((UniqueID) uid);
				if (!myitem)
				assert(myitem,": See Jon");
				*failedspotter=uid;
				if (myitem->Status.deaded == TRUE )
					return 0;
				else
					return uid; 
			}
			else
				return 0;
		}
	}
}

static	UniqueID Associate_Spotters[][3]=
{
	{UID_CL_RameHead,		UID_CH_HawksTor},
	{UID_CL_WestPrawle,		UID_CH_HawksTor,UID_CH_Ventnor},
	{UID_CL_Worth,			UID_CH_HawksTor,UID_CH_Ventnor},
	{UID_CH_Ventnor,		UID_CH_HawksTor,UID_CH_Pevensey},
	{UID_CL_Poling,			UID_CH_Ventnor,UID_CH_Pevensey},
	{UID_CL_Truleigh,		UID_CH_Ventnor,UID_CH_Pevensey},
	{UID_CL_BeachyHead,		UID_CH_Ventnor,UID_CH_Pevensey},
	{UID_CH_Pevensey,		UID_CH_Ventnor,UID_CH_Rye},
	{UID_CL_FairLight,		UID_CH_Pevensey,UID_CH_Rye},
	{UID_CH_Rye,			UID_CH_Pevensey,UID_CH_Dover},
	{UID_CH_Dover,			UID_CH_Rye,UID_CH_Dunkirk},
	{UID_CL_Foreness,		UID_CH_Dover,UID_CH_Dunkirk},
	{UID_CL_Whitstable,		UID_CH_Canewdon,UID_CH_Dunkirk},
	{UID_CH_Canewdon,		UID_CH_Dunkirk,UID_CH_Bromley},
	{UID_CH_Bromley,		UID_CH_Canewdon,UID_CH_Bawdsey},
	{UID_CL_Walton,			UID_CH_Bromley,UID_CH_Bawdsey},
	{UID_CH_Bawdsey,		UID_CH_Bromley,UID_CH_Darsham},
	{UID_CH_Darsham,		UID_CH_Bawdsey,UID_CH_StokeHolyCross},
	{UID_CL_Dunwich,		UID_CH_Darsham,UID_CH_StokeHolyCross},
	{UID_CH_StokeHolyCross,	UID_CH_Darsham,UID_CH_WestBeckham},
	{UID_CL_Happisburgh,	UID_CH_StokeHolyCross,UID_CH_WestBeckham},
	{UID_CH_WestBeckham,	UID_CH_StokeHolyCross,UID_CH_Steingot},
	{UID_CL_Ingoldmeis,		UID_CH_WestBeckham,UID_CH_Steingot},
	{UID_CH_Steingot,		UID_CH_WestBeckham},

	UID_NULL
};
static UniqueID	AlternateCHL[32][2]={UID_NULL};
static UniqueID	AlternateCH[32][2]={UID_NULL};

void	BuildSpotters()
{
	if (Associate_Spotters[0][0])
	{
		for (int i=0;Associate_Spotters[i][0];i++)
			if (Associate_Spotters[i][0]>=CHRadarBAND)
			{
				AlternateCH[Associate_Spotters[i][0]-CHRadarBAND][0]=Associate_Spotters[i][1];
				AlternateCH[Associate_Spotters[i][0]-CHRadarBAND][1]=Associate_Spotters[i][2];
			}
			else
			{
				AlternateCHL[Associate_Spotters[i][0]-CLRadarBAND][0]=Associate_Spotters[i][1];
				AlternateCHL[Associate_Spotters[i][0]-CLRadarBAND][1]=Associate_Spotters[i][2];

			}
		Associate_Spotters[0][0]=UID_NULL;
	}
}
UniqueID	ArtInt::GetSecondarySpotter(Coords3D& trg,UniqueID primary,int slot)
{
	if (primary==IllegalBAND || primary==UID_NULL)
		return primary;
	BuildSpotters();
	if (primary>=CHRadarBAND)
		primary=AlternateCH[primary-CHRadarBAND][slot];
	else
		primary=AlternateCHL[primary-CLRadarBAND][slot];
	if (primary)
	{
		ItemBasePtr spot=Persons2::ConvertPtrUID(primary);
		float rangesq=Math_Lib.DistanceSquared(trg.X-spot->World.X,trg.Z-spot->World.Z);
		float altsq=float(trg.Y)*trg.Y;
		rangesq/=(MILES03*MILES04);
		altsq/=(FT_1000*FT_1000);
		if (rangesq>altsq)
			primary=UID_NULL;
	}
	return primary;
}
UniqueID	ArtInt::GetSecondarySpotter(Coords3D& target,UniqueID primary)
{
	if (primary==IllegalBAND || primary==UID_NULL)
		return primary;
	for (int slot=0;slot<2;slot++)
	{
		UniqueID probreturn=GetSecondarySpotter(target,primary,slot);
		if (probreturn)
		{
			ItemBasePtr p=Persons2::ConvertPtrUID(probreturn);
			if (p->Status.deadtime==0)
				return probreturn;
		}
	}
	return UID_NULL;
}

bool	FormationItem::PlayerSequenceAudible(FileNum f)
{
	if (	formpos==0	||	Manual_Pilot.ControlledAC2==this)
	{
		_Miles.SequenceAudible(f);
		return(true);
	}
	return(false);
}
void	ArtInt::CleanUp()
{
	for (int i=0;i<ACARRAYSIZE;i++)
		ACArray[i]=NULL;
	gunstimer=0;
	exittimer=0;

	ACArrayInd = 0;
	MemberListInd = 0;
	CollideListInd = 0;
	for(int i = 0; i < MEMBERLISTSIZE; i++)
		MemberList[i] = 0;
}

bool	ArtInt::Add(AirStrucPtr ac)
{
	if (Remove(ac))
		_Error.EmitSysErr("Added AC already known");
	int	ind=Math_Lib.rnd(ACARRAYSIZE);
	while (ACArray[ind])
		if (--ind<0)
			break;
	if (ind<0)
	{
		ind=ACARRAYSIZE-1;
		while (ACArray[ind])
			if (--ind<0)
				_Error.EmitSysErr("Aircraft array is full!");
	}
	ACArray[ind]=ac;
	return(true);
}

bool	ArtInt::Remove(AirStrucPtr ac)
{
 	int ind=ACARRAYSIZE-1;
	do
		if (ACArray[ind]==ac)
		{
			ACArray[ind]=NULL;
			return(true);
		}
	while	(ind--);
	return(false);
}

#if defined(BOB_LINUX)
#include "bob_weather.h"
int bob_wx_sky(float* keep, float* vis_m, float* lowB, float* lowT)
{
	const ATMOSPHERE& s = MissManCampSky();
	long b[3], t[3]; int c[3];
	float lb = 0.f, lt = 0.f;
	for (int i = 0; i < 3; i++)
	{	b[i] = long(s.Layer[i].AltBase); t[i] = long(s.Layer[i].AltTop); c[i] = int(s.Layer[i].Cover);
		if (c[i] >= 200 && t[i] > b[i] && b[i] < 304800L)
		{	if (lt == 0.f || b[i] * 0.01f < lb) lb = b[i] * 0.01f;
			if (t[i] * 0.01f > lt) lt = t[i] * 0.01f; } }
	if (lowB) *lowB = lb;
	if (lowT) *lowT = lt;
	return bob_wx_classify(double(s.Visibility), b, t, c, keep, vis_m);
}
void bob_wx_cumulus_sky(float* keep, float* base_m)
{
	*keep = 1.f; *base_m = 0.f;
	if (!bob_wx_on()) return;
	const ATMOSPHERE& s = MissManCampSky();
	long b[3], t[3]; int c[3];
	for (int i = 0; i < 3; i++) { b[i] = long(s.Layer[i].AltBase); t[i] = long(s.Layer[i].AltTop); c[i] = int(s.Layer[i].Cover); }
	bob_wx_classify(double(s.Visibility), b, t, c, keep, NULL);
	*base_m = bob_wx_cumulus_base_m(b, t, c);
}
float bob_wx_cumulus_share()
{
	if (!bob_wx_on()) return 1.f;
	float k = 1.f; bob_wx_sky(&k, NULL, NULL, NULL);
	return k;
}
double bob_wx_sight_cm()
{
	if (!bob_wx_on()) return 1e30;
	float v = 30000.f; bob_wx_sky(NULL, &v, NULL, NULL);
	const double cm = double(v) * 100.0;
	return cm < double(VISIBLERANGE) ? cm : 1e30;
}
void bob_wx_frame_sky()
{
	float k = 1.f, v = 30000.f, lb = 0.f, lt = 0.f;
	const int kind = bob_wx_sky(&k, &v, &lb, &lt);
	bob_wx_frame(kind, v, lb, lt);
}
#endif
bool	ArtInt::Visible(AirStrucPtr eye,AirStrucPtr trg)
{
	Coords3D* eyepos=_DPlay.GetGoodACPosition(eye);
	Coords3D* trgpos=_DPlay.GetGoodACPosition(trg);
	if (trg->Status.deadtime)
		return(false);
	if (trg->leader && trg->information)
		return(false);
	if (trg->nationality==eye->nationality)
		if((eye->movecode == AUTO_COMBAT) && (eye->ai.unfriendly))
			return(false);
		else;
	else
		if((trg->leader) && ((trg->movecode == AUTO_COMBAT) || (trg->movecode == AUTO_COMBAT)) && (trg->ai.unfriendly))
			return(false);
	if (trg->ai.attacker && trg->ai.attacker->ai.unfriendly==trg && trg->ai.attacker->movecode>=AUTO_PRECOMBAT)
		return(false);
	int	delta=trgpos->X-eyepos->X;
	int delta2=trgpos->Z-eyepos->Z;
	int	visiblerange=VISIBLERANGE;
	if (eye->nationality==NAT_RED && trg->nationality==NAT_BLUE)
		if (trg->ai.radiosilent)
			visiblerange=METRES30KM;
		else
			visiblerange=METRES100KM;

	if (	delta<visiblerange && delta>-visiblerange
		&&	delta2<visiblerange && delta2>-visiblerange
		)
	{
		Item::InterceptandRange(eyepos,trgpos);
#if defined(BOB_LINUX)
		if (eye->Range<VISIBLERANGE && double(eye->Range)<bob_wx_sight_cm())
#else
		if (eye->Range<VISIBLERANGE)
#endif
			return(true);
	}
	if (eye->ai.unfriendly==trg)
		eye->ai.unfriendly=NULL;
	return(false);
}

#if defined(BOB_LINUX)
enum { BOB_VIS_SEEN = 0, BOB_VIS_AIRFRAME, BOB_VIS_SUN, BOB_VIS_BLOCKED, BOB_VIS_NOMODEL };
static bool bob_vis_exempt(AirStrucPtr eye)
{	static int ai = -1; if (ai < 0) ai = (getenv("BOB_AI_PILOT") && !getenv("BOB_AI_PILOT_OMNI")) ? 1 : 0;
	return eye->AcIsPlayer() && !ai; }
static const ShapeNum bob_cloudshapes[8] = { CLOUD1, CLOUD2, CLOUD3, CLOUD1, CLOUD1, CLOUD4, CLOUD2, CLOUD2 };
int bob_pcu_game_field(SLong cx, SLong cz, int32_t* x, int32_t* y, int32_t* z, int32_t* slot, int32_t* base_cm)
{
	int32_t halfh[8] = { 0, 0, 0, 0, 0, 0, 0, 0 };
	if (bob_pcu_on())
		for (int i = 0; i < 8; i++) halfh[i] = SLong(SHAPESTUFF.GetShapePtr(bob_cloudshapes[i])->sy) << 4;
	float keep = 1.f, wxb = 0.f;
	bob_wx_cumulus_sky(&keep, &wxb);
	const int32_t base = bob_pcu_base_for(wxb);
	if (base_cm) *base_cm = base;
	const int n = bob_pcu_field(cx, cz, shape::RandTable, halfh, base, x, y, z, slot);
	int m = 0;
	for (int i = 0; i < n; i++)
		if (bob_wx_cumulus_keep(long(x[i]), long(z[i]), keep))
		{	x[m] = x[i]; y[m] = y[i]; z[m] = z[i]; slot[m] = slot[i]; m++; }
	return m;
}
static int bob_vis_fluffy(double ex, double ey, double ez, double dx, double dy, double dz, double d2, int eyeid, int trgid, int tr)
{
	const SLong mx = SLong(ex + 0.5 * dx), mz = SLong(ez + 0.5 * dz);
	int32_t fx[BOB_PCU_MAX], fy[BOB_PCU_MAX], fz[BOB_PCU_MAX], fs[BOB_PCU_MAX], fbase = 0;
	const int n = bob_pcu_game_field(mx, mz, fx, fy, fz, fs, &fbase);
	for (int i = 0; i < n; i++)
	{	const int idx = fs[i];
		const double cxw = double(fx[i]), cyw = double(fy[i]), czw = double(fz[i]);
		static const double core = getenv("BOB_CLOUDVIS_CORE") ? atof(getenv("BOB_CLOUDVIS_CORE")) : 0.3;
		const double rad = core * double(SHAPESTUFF.GetShapePtr(bob_cloudshapes[idx])->Size) * 16.0;
		double s = ((cxw - ex) * dx + (cyw - ey) * dy + (czw - ez) * dz) / d2; if (s < 0) s = 0; if (s > 1) s = 1;
		const double px = ex + s * dx - cxw, py = ey + s * dy - cyw, pz = ez + s * dz - czw;
		bool hit = px * px + py * py + pz * pz < rad * rad;
		if (hit && bob_pcu_on())
		{
			const double ox = ex - cxw, oy = ey - cyw, oz = ez - czw;
			const double b = ox * dx + oy * dy + oz * dz, c = ox * ox + oy * oy + oz * oz - rad * rad, disc = b * b - d2 * c;
			double t0 = disc > 0 ? (-b - sqrt(disc)) / d2 : 1, t1 = disc > 0 ? (-b + sqrt(disc)) / d2 : 0;
			if (t0 < 0) t0 = 0; if (t1 > 1) t1 = 1;
			const double base = double(fbase);
			if (dy > 0) { const double tb = (base - ey) / dy; if (tb > t0) t0 = tb; }
			else if (dy < 0) { const double tb = (base - ey) / dy; if (tb < t1) t1 = tb; }
			else if (ey < base) t1 = t0 - 1;
			hit = t1 > t0;
		}
		if (hit)
		{	if (tr) { static int nt = 0; if (nt++ < 200) fprintf(stderr, "[cloudvis] id=%d -> %d blocked by cloud %d at (%.0f,%.0f,%.0f) m radius %.0f m, miss %.0f m, range %.0f m\n", eyeid,
				trgid, idx, cxw * 0.01, cyw * 0.01, czw * 0.01, rad * 0.01, sqrt(px * px + py * py + pz * pz) * 0.01, sqrt(d2) * 0.01); }
			return i; }
	}
	return -1;
}
static bool bob_vis_cloud(AirStrucPtr eye, AirStrucPtr trg)
{
	static int on = -1, tr = 0; if (on < 0) { on = getenv("BOB_NO_CLOUD_VIS") ? 0 : 1; tr = getenv("BOB_TRACE_CLOUDVIS") ? 1 : 0; }
	if (!on) return false;
	const double ex = double(eye->World.X), ey = double(eye->World.Y), ez = double(eye->World.Z);
	const double dx = double(trg->World.X) - ex, dy = double(trg->World.Y) - ey, dz = double(trg->World.Z) - ez;
	const double d2 = dx * dx + dy * dy + dz * dz;
	if (d2 < 1.0) return false;
	for (int i = 0; i < 3; i++)
	{	const double lo = double(MissManCampSky().Layer[i].AltBase), hi = double(MissManCampSky().Layer[i].AltTop);
		if (MissManCampSky().Layer[i].Cover < 255 || hi <= lo) continue;
		const double ty = ey + dy;
		const bool ein = ey > lo && ey < hi, tin = ty > lo && ty < hi;
		if (((ein || tin) && d2 > 30000.0 * 30000.0) || (ey <= lo && ty >= hi) || (ty <= lo && ey >= hi))
		{	if (tr) fprintf(stderr, "[cloudvis] id=%d -> %d blocked by cloud layer %d (%.0f-%.0f m)\n", int(eye->uniqueID.count), int(trg->uniqueID.count), i, lo * 0.01, hi * 0.01);
			return true; } }
	if (!Save_Data.hardwareconfig[HW_FLUFFYCLOUDS]) return false;
	const bool hit = bob_vis_fluffy(ex, ey, ez, dx, dy, dz, d2, int(eye->uniqueID.count), int(trg->uniqueID.count), tr) >= 0;
	{
		static int df = -1; if (df < 0) df = getenv("BOB_TRACE_CLOUDBASE_DIFF") ? 1 : 0;
		if (df && bob_pcu_on())
		{	const int was = bob_pcu_set_on(0);
			const bool old = bob_vis_fluffy(ex, ey, ez, dx, dy, dz, d2, -1, -1, 0) >= 0;
			bob_pcu_set_on(was);
			if (old != hit) { static long nd = 0; if (nd++ < 5000) fprintf(stderr, "[cbdiff] id=%d -> %d: flat base %s, game heights %s (eye %.0f m, target %.0f m, range %.0f m)\n",
				int(eye->uniqueID.count), int(trg->uniqueID.count), hit ? "blocked" : "clear", old ? "blocked" : "clear", ey * 0.01, (ey + dy) * 0.01, sqrt(d2) * 0.01); }
		}
	}
	return hit;
}
void bob_pcu_selftest(const int32_t* x, const int32_t* y, const int32_t* z, const int32_t* sl, int n, SLong vx, SLong vz)
{
	static SLong lastkey = -1; const SLong key = ((vx >> 20) << 11) ^ (vz >> 20);
	if (key == lastkey) return; lastkey = key;
	static int once = 0;
	if (!once) { once = 1;
		for (int i = 0; i < 8; i++) { const ShapeDescPtr sd = SHAPESTUFF.GetShapePtr(bob_cloudshapes[i]);
			fprintf(stderr, "[pcu-test] slot %d shape %d Size %d (%.0f m) sx %d sy %d sz %d (half-height %.0f m) core %.0f m\n", i, int(bob_cloudshapes[i]),
				int(sd->Size), sd->Size * 0.16, int(sd->sx), int(sd->sy), int(sd->sz), sd->sy * 0.16, 0.3 * sd->Size * 0.16); } }
	int same = 0, blocked = 0, clear = 0, cleartried = 0, lowhit = 0, climbhit = 0, orig = 0;
	float keep = 1.f, wxb = 0.f; bob_wx_cumulus_sky(&keep, &wxb);
	const double B = double(bob_pcu_base_for(wxb));
	int full = 0;
	{
		const SLong shift = 20, size = 1L << 20, step = size / 2; int q = 0;
		const SLong cx0 = ((vx >> shift) << shift) - size, cz0 = ((vz >> shift) << shift) - size;
		for (int szi = 0; szi < 3; szi++) for (int sxi = 0; sxi < 3; sxi++)
		{	const SLong cornX = cx0 + sxi * size, cornZ = cz0 + szi * size; SLong wy = 0, curZ = cornZ;
			for (int k = 0; k < 2; k++, curZ += step)
			{	SLong curX = cornX;
				for (int j = 0; j < 2; j++, curX += step)
				{	SLong wx = cornX, wz = cornZ; full++;
					const SLong n1 = SHAPE.Noise(wx, wy, wz); wx++; wy++; wz++;
					const SLong n2 = SHAPE.Noise(wx, wy, wz); wx++; wy++; wz++;
					const SLong newX = curX + ((n1 - 128) << 10), newZ = curZ + ((n2 - 128) << 10);
					const SLong newY = SHAPE.Noise(newX, wy, newZ) << 10; wy++;
					const int idx = (7 * SHAPE.Noise(newX, newY, newZ)) / 255;
					if (!bob_wx_cumulus_keep(long(newX), long(newZ), keep)) continue;
					if (q < n && x[q] == newX && z[q] == newZ && sl[q] == idx && (bob_pcu_on() || y[q] == FT_8000 + newY)) orig++;
					q++; } } } }
	for (int i = 0; i < n; i++)
	{	int32_t fx[BOB_PCU_MAX], fy[BOB_PCU_MAX], fz[BOB_PCU_MAX], fs[BOB_PCU_MAX];
		const int m = bob_pcu_game_field(x[i], z[i], fx, fy, fz, fs, NULL);
		for (int j = 0; j < m; j++) if (fx[j] == x[i] && fy[j] == y[i] && fz[j] == z[i] && fs[j] == sl[i]) { same++; break; }
		const double L = 600000.0;
		if (bob_vis_fluffy(double(x[i]) - 0.5 * L, double(y[i]), double(z[i]), L, 0, 0, L * L, -1, -1, 0) >= 0) blocked++;
		if (bob_pcu_on())
		{	cleartried++;
			if (bob_vis_fluffy(double(x[i]) - 0.5 * L, (B - 30000.0), double(z[i]), L, 0, 0, L * L, -1, -1, 0) < 0) clear++;
			if (bob_vis_fluffy(double(x[i]) - 0.5 * L, (B + 10000.0), double(z[i]), L, 0, 0, L * L, -1, -1, 0) >= 0) lowhit++;
			if (bob_vis_fluffy(double(x[i]) - 300000.0, (B - 30000.0), double(z[i]), 300000.0, double(y[i]) - (B - 30000.0), 0,
				300000.0 * 300000.0 + (double(y[i]) - (B - 30000.0)) * (double(y[i]) - (B - 30000.0)), -1, -1, 0) >= 0) climbhit++; }
		fprintf(stderr, "[pcu-test] cloud %d at (%.0f, %.0f, %.0f) m slot %d\n", i, x[i] * 0.01, y[i] * 0.01, z[i] * 0.01, int(sl[i]));
	}
	fprintf(stderr, "[pcu-test] weather %s, share %.2f, low-cloud base %.0f m: %d of %d slots\n", bob_wx_name(bob_wx_sky(NULL, NULL, NULL, NULL)), keep, wxb, n, full);
	fprintf(stderr, "[pcu-test] viewer sector (%d,%d): drawn %d; the game's own loop agrees %d/%d; same in the sight-test field %d/%d; level line through the centre blocked %d/%d; "
		"300 m under the common base clear %d/%d; 100 m over the base blocked %d/%d; climbing from 300 m under the base into the cloud blocked %d/%d (base %s %.0f m)\n",
		int(vx >> 20), int(vz >> 20), n, orig, n, same, n, blocked, n, clear, cleartried, lowhit, cleartried, climbhit, cleartried,
		bob_pcu_on() ? "on" : "off", B * 0.01);
}
int bob_ai_los(AirStrucPtr eye, AirStrucPtr trg, float* azo, float* elo)
{
	if (azo) *azo = -1; if (elo) *elo = 0;
	if (!eye || !trg || eye == trg) return BOB_VIS_SEEN;
	const double dx = double(trg->World.X - eye->World.X), dy = double(trg->World.Y - eye->World.Y), dz = double(trg->World.Z - eye->World.Z);
	const double r = sqrt(dx * dx + dy * dy + dz * dz);
	if (r < 100.0) return BOB_VIS_SEEN;
	if (r > bob_wx_sight_cm()) return BOB_VIS_BLOCKED;
	WorldStuff* w = mobileitem::currworld;
	if (w) {
		const double sx = double(w->sunpos.X - eye->World.X), sy = double(w->sunpos.Y - eye->World.Y), sz = double(w->sunpos.Z - eye->World.Z);
		const double sr = sqrt(sx * sx + sy * sy + sz * sz);
		if (sr > 0 && sy > 0 && (dx * sx + dy * sy + dz * sz) / (r * sr) > 0.9848) return BOB_VIS_SUN;
	}
	const int v = eye->classtype ? int(eye->classtype->visible) : -1;
	const bool bomber = v == JU88 || v == HE11 || v == DO17, twoSeat = v == BRISTO || v == DEF || v == ME110 || v == JU87;
	if (!bomber) {
		const int hs = 1, rs = 1;
		const double h = double(SWord(eye->hdg)) * 3.14159265 / 32768.0, p = double(SWord(eye->pitch)) * 3.14159265 / 32768.0, rl = double(SWord(eye->roll)) * 3.14159265 / 32768.0;
		const double Fx = hs * sin(h) * cos(p), Fy = sin(p), Fz = cos(h) * cos(p);
		const double R0x = hs * cos(h), R0z = -sin(h), U0x = -hs * sin(h) * sin(p), U0y = cos(p), U0z = -cos(h) * sin(p);
		const double Ux = U0x * cos(rl) + rs * R0x * sin(rl), Uy = U0y * cos(rl), Uz = U0z * cos(rl) + rs * R0z * sin(rl);
		const double Rx = R0x * cos(rl) - rs * U0x * sin(rl), Ry = -rs * U0y * sin(rl), Rz = R0z * cos(rl) - rs * U0z * sin(rl);
		const double f = (dx * Fx + dy * Fy + dz * Fz) / r, u = (dx * Ux + dy * Uy + dz * Uz) / r, s = (dx * Rx + dy * Ry + dz * Rz) / r;
		const double el = asin(u < -1 ? -1 : u > 1 ? 1 : u) * 57.29578, az = atan2(fabs(s), f) * 57.29578;
		if (azo) *azo = float(az); if (elo) *elo = float(el);
		if (getenv("BOB_VIS_CALIB")) {
			static unsigned long c = 0, ahead[2], upc[2][2], nb = 0; ++c;
			for (int a = 0; a < 2; a++) { const double sh = a ? -1 : 1;
				const double ff = (dx * sh * sin(h) * cos(p) + dy * sin(p) + dz * cos(h) * cos(p)) / r; if (ff > 0.94) ahead[a]++;
				if (ff > 0.5 && fabs(rl) > 0.5) { if (!a) nb++;
					for (int q = 0; q < 2; q++) { const double sr = q ? -1 : 1;
						const double uu = (dx * (-sh * sin(h) * sin(p) * cos(rl) + sr * sh * cos(h) * sin(rl)) + dy * cos(p) * cos(rl) + dz * (-cos(h) * sin(p) * cos(rl) - sr * sin(h) * sin(rl))) / r;
						if (uu > 0) upc[a][q]++; } } }
			if (c % 5000 == 0) fprintf(stderr, "[viscal] n=%lu ahead(h+ h-)=%lu %lu  banked=%lu up(h+r+ h+r- h-r+ h-r-)=%lu %lu %lu %lu\n", c, ahead[0], ahead[1], nb, upc[0][0], upc[0][1], upc[1][0], upc[1][1]);
		}
		const double lim = twoSeat ? -15.0 : az <= 30 ? -8.0 : az <= 100 ? -20.0 : az <= 150 ? -15.0 : (v == ME109 ? 20.0 : 10.0);
		if (el < lim) return BOB_VIS_AIRFRAME;
	}
	AirStrucPtr cand[6] = { eye->Leader(), eye->Follower(), trg->Leader(), trg->Follower(), eye->ai.attacker, trg->ai.attacker };
	for (int i = 0; i < 6; i++) {
		AirStrucPtr o = cand[i];
		if (!o || o == eye || o == trg || o->Status.deadtime) continue;
		const double ox = double(o->World.X - eye->World.X), oy = double(o->World.Y - eye->World.Y), oz = double(o->World.Z - eye->World.Z);
		const double t = (ox * dx + oy * dy + oz * dz) / r;
		if (t <= 0 || t >= r - 500.0) continue;
		const double px = ox - dx * t / r, py = oy - dy * t / r, pz = oz - dz * t / r;
		const int ov = o->classtype ? int(o->classtype->visible) : -1;
		const double half = (ov == JU88 || ov == HE11 || ov == DO17) ? 1100.0 : (ov == ME110 || ov == BRISTO || ov == DEF) ? 800.0 : 550.0;
		if (px * px + py * py + pz * pz < half * half) return BOB_VIS_BLOCKED;
	}
	if (bob_vis_cloud(eye, trg)) return BOB_VIS_BLOCKED;
	return BOB_VIS_SEEN;
}
#include <time.h>
int bob_cloud_hides(const Coords3D& a, const Coords3D& b)
{
	{	static double force = -2, t0 = 0;
		if (force == -2) { const char* e = getenv("BOB_TEST_PADCLOUD"); force = (e && *e) ? atof(e) : -1; }
		if (force >= 0) { struct timespec ts; clock_gettime(CLOCK_MONOTONIC, &ts); const double now = ts.tv_sec + ts.tv_nsec * 1e-9;
			if (t0 == 0) t0 = now; if (now - t0 >= force) return 1; }
	}
	const double dy = double(b.Y) - double(a.Y), dx = double(b.X) - double(a.X), dz = double(b.Z) - double(a.Z);
	const double r = sqrt(dx * dx + dy * dy + dz * dz);
	if (r < 1.0) return 0;
	for (int i = 0; i < 3; i++) {
		const Cloud& L = MissManCampSky().Layer[i];
		if (L.Cover < 64 || L.AltTop <= L.AltBase) continue;
		double t0 = 0, t1 = 1;
		if (dy == 0) { if (a.Y < L.AltBase || a.Y > L.AltTop) continue; }
		else {
			double ta = (double(L.AltBase) - a.Y) / dy, tb = (double(L.AltTop) - a.Y) / dy;
			if (ta > tb) { const double t = ta; ta = tb; tb = t; }
			if (ta > t0) t0 = ta; if (tb < t1) t1 = tb;
			if (t1 <= t0) continue;
		}
		if ((t1 - t0) * r < 8000.0) continue;
		const double tm = (t0 + t1) * 0.5;
		const double mx = a.X + dx * tm, mz = a.Z + dz * tm;
		bool cloud = L.Cover >= 128;
		Grid_Byte* g = Grid_Base::gridfiles ? Grid_Base::gridfiles[Grid_Base::GF_CLOUDLAYER0 + i].getdata() : NULL;
		if (g && g != (Grid_Byte*)NULL) cloud = g->getWorld(ULong(long(mx)), ULong(long(mz))) >= 128;
		if (cloud) return i + 1;
	}
	return 0;
}
bool bob_ai_sees(AirStrucPtr eye, AirStrucPtr trg)
{
	static int on = -1; if (on < 0) on = getenv("BOB_NO_AI_VIS") ? 0 : 1;
	if (!on || !eye || !trg || bob_vis_exempt(eye)) return true;
	const int w = bob_ai_los(eye, trg, NULL, NULL);
	return w == BOB_VIS_SEEN || w == BOB_VIS_NOMODEL;
}
static bool bob_vis_keeps(int man)
{
	switch (man) {
	case MANOEUVRE_LOOKROUND: case MANOEUVRE_TOPCOVER: case MANOEUVRE_FORCETOPCOVER: case MANOEUVRE_WELDEDWINGMAN:
	case MANOEUVRE_BAILOUT: case MANOEUVRE_SPINRECOVERY: case MANOEUVRE_GOHOME: case MANOEUVRE_DIVEFORHOME:
	case MANOEUVRE_CLIMBFORHOME: case MANOEUVRE_MAKEFORFRIENDLY: return true;
	}
	return false;
}
void bob_ai_vis_tick(AirStrucPtr eye)
{
	static int tr = -1, on = -1; if (tr < 0) { tr = getenv("BOB_TRACE_VIS") ? 1 : 0; on = getenv("BOB_NO_AI_VIS") ? 0 : 1; }
	if ((!tr && !on) || !eye || bob_vis_exempt(eye) || !eye->ai.unfriendly || eye->ai.unfriendly->Status.size != AIRSTRUCSIZE) return;
	AirStrucPtr trg = AirStrucPtr(eye->ai.unfriendly);
	static struct { int id, trg, hidden_cs; bool lost; } st[1024];
	const int id = int(eye->uniqueID.count); auto& s = st[(unsigned(id) * 2654435761u >> 8) & 1023];
	if (s.id != id || s.trg != int(trg->uniqueID.count)) { s.id = id; s.trg = int(trg->uniqueID.count); s.hidden_cs = 0; s.lost = false; }
	static unsigned long n[5], tot = 0, nlost = 0, nfound = 0;
	float az, el; const int why = bob_ai_los(eye, trg, &az, &el);
	n[why]++; tot++;
	if (why == BOB_VIS_SEEN || why == BOB_VIS_NOMODEL) {
		s.hidden_cs = 0;
		if (s.lost) { s.lost = false; nfound++;
			extern bool bdg_ext_holds(AirStrucPtr);
			if (on && !bdg_ext_holds(eye)) { eye->ai.manoeuvre = MANOEUVRE_SELECT; eye->ai.ManStep = PHASE0; }
			if (tr && nfound <= 40) fprintf(stderr, "[vis] id=%d regains sight of %d\n", id, s.trg); }
	} else {
		s.hidden_cs += Timer_Code.FRAMETIME;
		const int grace = 100 + 200 * int(eye->ai.combatskill) / int(SKILL_HERO);
		if (!s.lost && s.hidden_cs > grace) { s.lost = true; nlost++;
			if (tr && nlost <= 40) fprintf(stderr, "[vis] id=%d loses sight of %d (%s) bearing %.0f elevation %.0f range %d m, man was %d; nose pitch Ori %.0f / ai %.0f roll %.0f\n", id, s.trg,
			        why == BOB_VIS_AIRFRAME ? "airframe" : why == BOB_VIS_SUN ? "sun" : "blocked", az, el, int(eye->Distance3D(&trg->World) / 100), int(eye->ai.manoeuvre),
			        eye->fly.pModel ? asin(eye->fly.pModel->Ori.z.y) * 57.29578 : -999.0, double(SWord(eye->pitch)) * 180.0 / 32768.0, double(SWord(eye->roll)) * 180.0 / 32768.0); }
		extern bool bdg_gdef_holds(AirStrucPtr);
		if (on && s.lost && !bob_vis_keeps(int(eye->ai.manoeuvre)) && !bdg_gdef_holds(eye)) { eye->ai.manoeuvre = MANOEUVRE_LOOKROUND; eye->ai.ManStep = PHASE0; }
	}
	if (tr && tot % 5000 == 0)
		fprintf(stderr, "[vis] samples=%lu seen=%lu airframe=%lu sun=%lu blocked=%lu nomodel=%lu lost=%lu regained=%lu\n", tot, n[0], n[1], n[2], n[3], n[4], nlost, nfound);
}
#endif
bool	ArtInt::Seen(AirStrucPtr eye,AirStrucPtr trg)
{
#if defined(BOB_LINUX)
	if (eye != trg && eye->nationality != trg->nationality && eye->ai.unfriendly != trg && !bob_vis_exempt(eye) && !getenv("BOB_NO_AI_VIS")) {
		const int w = bob_ai_los(eye, trg, NULL, NULL);
		if (w != BOB_VIS_SEEN && w != BOB_VIS_NOMODEL) return(false);
	}
#endif
	if(eye->Distance3DSquared(&trg->World) > FP(VISIBLERANGE) * FP(VISIBLERANGE))
		return(false);
	else
	{
		if(eye->ai.unfriendly != trg)
		{
			enum	CentWord {	PCW_1=655,PCW_2=1300,PCW_5=3277,
									PCW_10=6553,PCW_20=13107,
									PCW_25=16384,PCW_50=32768,PCW_75=49100,
									PCW_80=52430,PCW_90=59000,
									PCW_95=62250,PCW_99=64900,PCW_100=65535
									};
			ULong	prob=PCW_100;
			ULong	tprob;

			if(trg->World.Y > eye->World.Y)
			{
				tprob = PCW_100;
				WorldStuff*	worldptr = mobileitem::currworld;
				FP dotprod =  (trg->World.X - eye->World.X) * (worldptr->sunpos.X - eye->World.X)
							+ (trg->World.Y - eye->World.Y) * (worldptr->sunpos.Y - eye->World.Y)
							+ (trg->World.Z - eye->World.Z) * (worldptr->sunpos.Z - eye->World.Z);
				if(dotprod > 0)
				{
					dotprod = (dotprod * dotprod)
								/ (eye->Distance3DSquared(&worldptr->sunpos) * eye->Distance3DSquared(&trg->World));
					if(dotprod > 0.9)
						tprob *= (1 - dotprod) / 0.1;
				}

				prob = (prob * tprob) >> 16;
			}

			eye->InterceptandRange(trg);
			tprob = FP(PCW_100);
			FP range100 = VISIBLERANGE * 0.2;
			if(eye->Range > range100)
				tprob *= range100 * range100 / (FP(eye->Range) * FP(eye->Range));

			prob = (prob * tprob) >> 16;

			tprob = PCW_10;
			SWord abshdg = AbsAngle(SWord(item::HdgIntercept - eye->hdg));
			SWord dpitch = SWord(item::PitchIntercept - eye->pitch);
			switch(eye->classtype->visible)
			{
				case SPIT:
				case HURR:
				case ME109:
				{
					if(abshdg <= ANGLES_45Deg)
					{
						if(dpitch > SWord(ANGLES_330Deg))
							tprob = PCW_100;
					}
					else if(abshdg <= ANGLES_90Deg)
					{
						if(dpitch > SWord(ANGLES_330Deg))
							tprob = PCW_75;
					}
					else if(abshdg <= ANGLES_135Deg)
					{
						if(dpitch > SWord(ANGLES_315Deg))
							tprob = PCW_50;
					}
					else
					{
						if(dpitch > SWord(ANGLES_350Deg))
							tprob = PCW_25;
					}
					break;
				}

				case BRISTO:
				case DEF:
				case ME110:
				case JU87:
				{
					if(abshdg <= ANGLES_45Deg)
					{
						if(dpitch > SWord(ANGLES_330Deg))
							if((eye != Persons2::PlayerGhostAC) && (eye != Persons2::PlayerSeenAC))
								tprob = PCW_100;
							else
								tprob = PCW_10;
					}
					else if(abshdg <= ANGLES_90Deg)
					{
						if(dpitch > SWord(ANGLES_350Deg))
							if((eye != Persons2::PlayerGhostAC) && (eye != Persons2::PlayerSeenAC))
								tprob = PCW_75;
							else
								tprob = PCW_25;
					}
					else if(abshdg <= ANGLES_135Deg)
					{
						if(dpitch > SWord(ANGLES_315Deg))
							tprob = PCW_75;
					}
					else
					{
						if(dpitch > SWord(ANGLES_350Deg))
							tprob = PCW_100;
					}
					break;
				}

				case JU88:
				case HE11:
				case DO17:
				{
					tprob = PCW_100;
					break;
				}
				break;
			}
			prob = (prob * tprob) >> 16;

			tprob = PCW_100;
			for(SWord i = 0; i < 3; i++)
			{
				if((eye->World.Y > MissManCampSky().Layer[i].AltBase) && (eye->World.Y < MissManCampSky().Layer[i].AltTop))
					tprob = (tprob * (255 - MissManCampSky().Layer[i].Cover)) >> 8;

				if((trg->World.Y > MissManCampSky().Layer[i].AltBase) && (trg->World.Y < MissManCampSky().Layer[i].AltTop))
					tprob = (tprob * (255 - MissManCampSky().Layer[i].Cover)) >> 8;

				if((eye->World.Y < MissManCampSky().Layer[i].AltBase) && (trg->World.Y > MissManCampSky().Layer[i].AltTop))
					tprob = (tprob * (255 - MissManCampSky().Layer[i].Cover)) >> 8;

				if((trg->World.Y < MissManCampSky().Layer[i].AltBase) && (eye->World.Y > MissManCampSky().Layer[i].AltTop))
					tprob = (tprob * (255 - MissManCampSky().Layer[i].Cover)) >> 8;
			}
			prob = (prob * tprob) >> 16;


			if(		(Persons2::PlayerGhostAC == eye)
				&&	(item::Range < COMBATRANGE)
				&&	(!Save_Data.gamedifficulty[GD_AUTOVECTORING])	)
  				prob = PCW_100;
				

			int numeyes = eye->fly.numinsag;		if(numeyes == 0)	numeyes = 1;
			int numtrgs = trg->fly.numinsag;		if(numtrgs == 0)	numtrgs = 1;
			for(int ne = 1; ne <= numeyes; ne++)
				for(int nt = 1; nt <= numtrgs; nt++)
					if(Math_Lib.rnd() < prob)
						return(true);

			return(false);
		}
		else
			return(true);
	}
}

void	ArtInt::VisibleCheck()
{
	VisibleAcCheck();
	VisibleAAACheck();

	if(!(ACArrayInd & 0x7f) && (MemberListInd == 0))
	{			
		mobileitem*	tmpac = mobileitem::ACList;
		while (tmpac)
		{
			MinAnimData*	mad = (MinAnimData*)tmpac->Anim;
			if (	(mad->itemstate < DYING)
				&&	(mad->IsInvisible == 0)
				&&	(tmpac->movecode != AUTO_SPAREAC)	)
				Fake_Damage.TestForBalloon(tmpac);

			tmpac = tmpac->nextmobile;
		}
	}

	if(gunstimer > 0)
	{
		gunstimer -= Timer_Code.FRAMETIME;
		if(gunstimer <= 0)
		{
			AirStrucPtr player = Persons2::PlayerGhostAC;
			SendMsgAndCall(MESSAGE_STRUC(SCRIPT_NULL, MSG_CLEAR, player, player, player), RealTestGuns);
			gunstimer = 0;
		}
	}

	if(exittimer > 0)
	{
		exittimer -= Timer_Code.FRAMETIME;
		if(exittimer <= 0)
		{
			AirStrucPtr player = Persons2::PlayerGhostAC;
			SendMsgAndCall(MESSAGE_STRUC(PHRASE_THINKING, MSG_CLEAR, player, player, player), SetupQuitContinue);
			exittimer = 0;
		}
	}

	if(		(mobileitem::timeofday >= GR_OkToQuit3DNow)	)
	{
		AirStrucPtr player = Persons2::PlayerGhostAC;
		GR_OkToQuit3DNow = GR_OkToQuit3DNow+MINS100*3;
		OverLay.CancelAccel();
		SendMsgAndCall(MESSAGE_STRUC(PHRASE_THINKING, MSG_CLEAR, player, player, player), SetupQuitContinue);
	}


	AirStrucPtr player = Persons2::PlayerGhostAC;
	if(		(player->nationality == NAT_RAF) && (!(mobileitem::timeofday & 0x01ff))
		&&	((!_DPlay.Implemented) || (_DPlay.Implemented && _DPlay.GameType>=DPlay::COMMSQUICKMISSION))
		&&	((Persons2::PlayerGhostAC->movecode != AUTO_TRAININGTAKEOFF) && (Persons2::PlayerGhostAC->movecode != AUTO_TRAININGLANDING))	)
	{
		if(player->World.X - player->World.Z > METRES100KM)
		{
			Grid_Base* cornerAlt = (Grid_Base*)Grid_Base::gridfiles[Grid_Base::GF_CORNERALT].getdata();
			int Y = cornerAlt->getWorld(player->World.X, player->World.Z );
			if((Y > 0) && (player->World.Y > Y + FT_500))
			{
				OverLay.CancelAccel();
				WorldStuff*	worldptr = mobileitem::currworld;
				Trans_Obj.LaunchFlak(player,BFLAK,*worldptr);
				if(Save_Data.gamedifficulty[GD_VULNERABLE])
				{
					AirStrucPtr seenac = Persons2::PlayerSeenAC;
					AircraftAnimData* adptr = (AircraftAnimData*)seenac->Anim;
					switch(Math_Lib.rnd(16))
					{
						case 0:		SHAPE.ForceDamage(seenac, seenac, &adptr->LEFTWINGIN,  BS_DEAD);	break;
						case 1:		SHAPE.ForceDamage(seenac, seenac, &adptr->RIGHTWINGIN, BS_DEAD);	break;
						default:	break;
					}
				}
			}
		}
	}

#ifndef NDEBUG

#ifdef  PRINT_SQUADRON
	int line = 0;
	for(AirStrucPtr ld = Persons2::PlayerGhostAC->FindFormpos0(); ld; ld = ld->fly.nextflight)
		for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
		{
			PrintVar(0, line, "Pos %.0f ", FP(ac->formpos));
			PrintVar(7, line, "Move %.0f ", FP(ac->movecode));
			PrintVar(15, line, "Step %.0f ", FP(ac->ai.ManStep));
			line++;
		}
#endif

#ifdef  PRINT_SQUADRONS
	if(!(ACArrayInd & 0x0f) && (MemberListInd == 0))
	{
		for(SWord y = 0; y < 25; y++)
			PrintString(0, y, "                                   ");
		y = 0;
		for(int i = 0; i < ACARRAYSIZE; i++)
			if(		((ACArray[i]) && (ACArray[i]->movecode != AUTOSAG_WAITTAKEOFF))
				&&	(	((!ACArray[i]->fly.leadflight) || (ACArray[i]->waypoint != ACArray[i]->fly.leadflight->waypoint))
					||	((ACArray[i]->movecode != AUTO_FOLLOWWP) && (ACArray[i]->movecode != AUTOSAG_TRACKEXPFOLLOW))	
					||	(ACArray[i]->ai.unfriendly) || (ACArray[i]->ai.attacker)	)	)
			{
				AirStrucPtr group = ACArray[i];
				switch(group->classtype->visible)
				{
					case SPIT:		PrintString(0, y, "SPIT ");	break;
					case HURR:		PrintString(0, y, "HURR ");	break;
					case ME109:		PrintString(0, y, "M109 ");	break;
					case ME110:		PrintString(0, y, "M110 ");	break;
					case JU87:		PrintString(0, y, "JU87 ");	break;
					case DEF:		PrintString(0, y, "DEFI ");	break;
					case BRISTO:	PrintString(0, y, "BLEN ");	break;
					case JU88:		PrintString(0, y, "JU88 ");	break;
					case HE11:		PrintString(0, y, "H111 ");	break;
					case DO17:		PrintString(0, y, "DO17 ");	break;
					case JU52:		PrintString(0, y, "HE59 ");	break;
				}

				AirStrucPtr leadac = group->GetLeadAc();
				if(leadac->fly.numinsag)
					PrintString(5, y, "sag");
				else
					PrintString(5, y, "EXP");

				if(group->ai.attacker)
					PrintString(8, y, "@");
				else
					PrintString(8, y, " ");
				
				PrintVar(9, y, "%.0f", FP(CountSquadronSize(leadac)));

				if(group->ai.unfriendly)
				{
					if(leadac->classtype->aerobaticfactor == AEROBATIC_LOW)
						PrintString(11, y, "-");
					else
						PrintString(11, y, "*");
				}
				else
					PrintString(11, y, " ");
				
				switch(leadac->movecode)
				{
					case AUTO_FOLLOWWP:				PrintString(12, y, "AUTO_FOLLOWWP ");			break;
					case AUTO_NOPPILOT:				PrintString(12, y, "AUTO_NOPPILOT ");			break;
					case AUTO_WAIT4TIME:			PrintString(12, y, "AUTO_WAIT4TIME ");			break;
					case AUTO_TAXI:					PrintString(12, y, "AUTO_TAXI ");				break;
					case AUTO_TAKEOFF:				PrintString(12, y, "AUTO_TAKEOFF ");			break;
					case GROUND_TAXI:				PrintString(12, y, "GROUND_TAXI ");				break;
					case AUTO_TELLLEADER:			PrintString(12, y, "AUTO_TELLLEADER ");			break;
					case AUTO_FOLLOWTHELEADER:		PrintString(12, y, "AUTO_FOLLOWTHELEADER ");	break;
					case AUTO_SPIRAL2GROUND:		PrintString(12, y, "AUTO_SPIRAL2GROUND ");		break;
					case AUTO_RESURRECT:			PrintString(12, y, "AUTO_RESURRECT ");			break;
					case AUTO_DEATHSEQUENCE:		PrintString(12, y, "AUTO_DEATHSEQUENCE ");		break;
					case AUTO_TRAININGTAKEOFF:		PrintString(12, y, "AUTO_TRAININGTAKEOFF ");	break;
					case AUTO_TRAININGLANDING:		PrintString(12, y, "AUTO_TRAININGLANDING ");	break;
					case AUTO_TRAININGFORMATION:	PrintString(12, y, "AUTO_TRAININGFORMATION ");	break;
					case AUTO_CRASHSKID:			PrintString(12, y, "AUTO_CRASHSKID ");			break;
					case AUTO_CRASHROLL:			PrintString(12, y, "AUTO_CRASHROLL ");			break;
					case AUTO_CRASHONEWHEEL:		PrintString(12, y, "AUTO_CRASHONEWHEEL ");		break;
					case AUTO_CRASHNOSE:			PrintString(12, y, "AUTO_CRASHNOSE ");			break;
					case AUTO_CRASHFLIP:			PrintString(12, y, "AUTO_CRASHFLIP ");			break;
					case AUTO_CRASHTUMBLE:			PrintString(12, y, "AUTO_CRASHTUMBLE ");		break;
					case AUTO_BOMB:					PrintString(12, y, "AUTO_BOMB ");				break;
					case AUTO_COVER:				PrintString(12, y, "AUTO_COVER ");				break;
					case AUTO_STRAFFE:				PrintString(12, y, "AUTO_STRAFFE ");			break;
					case AUTO_BALLOON:				PrintString(12, y, "AUTO_BALLOON ");			break;
					case AUTO_RECONN:				PrintString(12, y, "AUTO_RECONN ");				break;
					case AUTO_ARTSPOT:				PrintString(12, y, "AUTO_ARTSPOT ");			break;
					case AUTO_HITWATER:				PrintString(12, y, "AUTO_HITWATER ");			break;
					case AUTO_TRACKINGBOGIE:		PrintString(12, y, "AUTO_TRACKINGBOGIE ");		break;
					case AUTO_TRACKINGBANDIT:		PrintString(12, y, "AUTO_TRACKINGBANDIT ");		break;
					case AUTO_PRECOMBAT:			PrintString(12, y, "AUTO_PRECOMBAT ");			break;
					case AUTO_LANDING:				PrintString(12, y, "AUTO_LANDING ");			break;
					case AUTO_FAC:					PrintString(12, y, "AUTO_FAC ");				break;
					case AUTO_CAS:					PrintString(12, y, "AUTO_CAS ");				break;
					case AUTO_ACCELERATE:			PrintString(12, y, "AUTO_ACCELERATE ");			break;
					case AUTO_MISSIONDICETHROW:		PrintString(12, y, "AUTO_MISSIONDICETHROW ");	break;
					case AUTO_COMMSACCEL:			PrintString(12, y, "AUTO_COMMSACCEL ");			break;
					case GROUND_TOGLOBREF:			PrintString(12, y, "GROUND_TOGLOBREF ");		break;
					case GROUND_BLOKE:				PrintString(12, y, "GROUND_BLOKE ");			break;
					case GROUND_EMERGENCY:			PrintString(12, y, "GROUND_EMERGENCY ");		break;
					case GROUND_HALTTRUCK:			PrintString(12, y, "GROUND_HALTTRUCK ");		break;
					case AUTO_LAST:					PrintString(12, y, "AUTO_LAST ");				break;
					case AUTOSAG_FIRST:				PrintString(12, y, "AUTOSAG_FIRST ");			break;
					case AUTOSAG_FOLLOWWPHOME:		PrintString(12, y, "AUTOSAG_FOLLOWWPHOME ");	break;
					case AUTOSAG_REFUELLING:		PrintString(12, y, "AUTOSAG_REFUELLING ");		break;
					case AUTOSAG_COMBAT:			PrintString(12, y, "AUTOSAG_COMBAT ");			break;
					case AUTOSAG_COMBATCIRCLES:		PrintString(12, y, "AUTOSAG_COMBATCIRCLES ");	break;
					case AUTOSAG_POSTCOMBAT:		PrintString(12, y, "AUTOSAG_POSTCOMBAT ");		break;
					case AUTOSAG_BOMBAPPROACH:		PrintString(12, y, "AUTOSAG_BOMBAPPROACH ");	break;
					case AUTOSAG_TRACKEXPFOLLOW:	PrintString(12, y, "AUTOSAG_TRACKEXPFOLLOW ");	break;
					case AUTOSAG_TRACKEXPCOMBAT:	PrintString(12, y, "AUTOSAG_TRACKEXPCOMBAT ");	break;
					case AUTOSAG_DESTROYED:			PrintString(12, y, "AUTOSAG_DESTROYED ");		break;
					case AUTOSAG_DEATHGLIDE:		PrintString(12, y, "AUTOSAG_DEATHGLIDE ");		break;
					case AUTOSAG_LAST:				PrintString(12, y, "AUTOSAG_LAST ");			break;
				}
				PrintVar(26, y, " %.0f ", FP(leadac->waypoint->wpname));

				int fuel = 0;
				for(int i = 0; i < 4; i++)
					fuel += leadac->fly.fuel_content[i];

				PrintVar(28, y, " %.0f ", FP(FP(fuel) / (10.0 * FP(leadac->classtype->maxintfuel))));

				y++;
			}

	}

 	COORDS3D AcPos;
	AcPos.X = Persons2::PlayerSeenAC->World.X;
	if(Persons2::PlayerSeenAC->World.Y > 5000)
		AcPos.Y = Persons2::PlayerSeenAC->World.Y - 5000;
	else AcPos.Y = 0;
	AcPos.Z = Persons2::PlayerSeenAC->World.Z;
	int TempGroundAlt = _Collide.GroundAltitude(AcPos);

#endif

#ifdef  PRINT_COMBAT

	for(int i = 0; i < ACARRAYSIZE; i++)
		if((ACArray[i]) && ((ACArray[i]->movecode == AUTO_COMBAT) || (ACArray[i]->movecode == AUTO_PRECOMBAT)) )
		{
			AirStrucPtr leadac = ACArray[i]->FindFormpos0();

			WeapAnimData*	weapon;
			SLong			xpos, ypos, zpos;							
			UWord			index;										
			ULong			mvel;										
			UWord			mdelay,mburst;								

			SWord y = 10;
			SWord dx = 0;
			for(AirStrucPtr lead = leadac; lead; lead = lead->fly.nextflight)
				for(AirStrucPtr foll = lead; foll; foll = foll->Follower())
				{
					if(foll->nationality == NAT_LUF)
						dx = 40;

					if(foll == Persons2::PlayerGhostAC)
						foll = Persons2::PlayerSeenAC;

					if(foll->movecode == AUTO_COMBAT)
						PrintString(0 + dx, y, "COM ");
					else if(foll->movecode == AUTO_PRECOMBAT)
						PrintString(0 + dx, y, "PRE ");
					else
						PrintString(0 + dx, y, "??? ");

					switch(foll->ai.manoeuvre)
					{
						case MANOEUVRE_SELECT:				PrintString(4 + dx, y, "SELECT ");				break;
						case MANOEUVRE_LOOKROUND:			PrintString(4 + dx, y, "LOOKROUND ");			break;
						case MANOEUVRE_WELDEDWINGMAN:		PrintString(4 + dx, y, "WELDEDWINGMAN ");		break;
						case MANOEUVRE_BAILOUT:				PrintString(4 + dx, y, "BAILOUT ");				break;
						case MANOEUVRE_TOPCOVER:			PrintString(4 + dx, y, "TOPCOVER ");			break;
						case MANOEUVRE_FORCETOPCOVER:		PrintString(4 + dx, y, "FORCETOPCOVER ");		break;
						case MANOEUVRE_LINEABREAST:			PrintString(4 + dx, y, "LINEABREAST ");			break;
						case MANOEUVRE_PINCER:				PrintString(4 + dx, y, "PINCER ");				break;
						case MANOEUVRE_MULTIWAVE:			PrintString(4 + dx, y, "MULTIWAVE ");			break;
						case MANOEUVRE_DIVEANDZOOM:			PrintString(4 + dx, y, "DIVEANDZOOM ");			break;
						case MANOEUVRE_LEADPURSUIT:			PrintString(4 + dx, y, "LEADPURSUIT ");			break;
						case MANOEUVRE_LAGPURSUIT:			PrintString(4 + dx, y, "LAGPURSUIT ");			break;
						case MANOEUVRE_SPLITMANOEUVRE:		PrintString(4 + dx, y, "SPLITMANOEUVRE ");		break;
						case MANOEUVRE_HEADON:				PrintString(4 + dx, y, "HEADON ");				break;
						case MANOEUVRE_LINEASTERN:			PrintString(4 + dx, y, "LINEASTERN ");			break;
						case MANOEUVRE_VICATTACK:			PrintString(4 + dx, y, "VICATTACK ");			break;
						case MANOEUVRE_BARRELROLLATTACK:	PrintString(4 + dx, y, "BARRELROLLATTACK ");	break;
						case MANOEUVRE_SCISSORS:			PrintString(4 + dx, y, "SCISSORS ");			break;
						case MANOEUVRE_MILDSCISSORS:		PrintString(4 + dx, y, "MILDSCISSORS ");		break;
						case MANOEUVRE_TURNINGFIGHT:		PrintString(4 + dx, y, "TURNINGFIGHT ");		break;
						case MANOEUVRE_SPLITS:				PrintString(4 + dx, y, "SPLITS ");				break;
						case MANOEUVRE_ZOOMANDDROP:			PrintString(4 + dx, y, "ZOOMANDDROP ");			break;
						case MANOEUVRE_STRAIGHTANDLEVEL:	PrintString(4 + dx, y, "STRAIGHTANDLEVEL ");	break;
						case MANOEUVRE_SPINOUT:				PrintString(4 + dx, y, "SPINOUT ");				break;
						case MANOEUVRE_DIVEFORHOME:			PrintString(4 + dx, y, "DIVEFORHOME ");			break;
						case MANOEUVRE_GOHOME:				PrintString(4 + dx, y, "GOHOME ");				break;
						case MANOEUVRE_MAKEFORFRIENDLY:		PrintString(4 + dx, y, "MAKEFORFRIENDLY ");		break;
						case MANOEUVRE_MOVEAWAY:			PrintString(4 + dx, y, "MOVEAWAY ");			break;
						case MANOEUVRE_ACCIDENTALSPINOUT:	PrintString(4 + dx, y, "ACCIDENTALSPINOUT ");	break;
						case MANOEUVRE_VERTICALLOOP:		PrintString(4 + dx, y, "VERTICALLOOP ");		break;
						case MANOEUVRE_IMMELMANNTURN:		PrintString(4 + dx, y, "IMMELMANNTURN ");		break;
						case MANOEUVRE_IMMELMANN:			PrintString(4 + dx, y, "IMMELMANN ");			break;
						case MANOEUVRE_STAYWITHPREY:		PrintString(4 + dx, y, "STAYWITHPREY ");		break;
						case MANOEUVRE_CLIMBFORHOME:		PrintString(4 + dx, y, "CLIMBFORHOME ");		break;
						case MANOEUVRE_STRAIGHTDIVE:		PrintString(4 + dx, y, "STRAIGHTDIVE ");		break;
						case MANOEUVRE_STANDONTAIL:			PrintString(4 + dx, y, "STANDONTAIL ");			break;
						case MANOEUVRE_SHOOTTOFRIGHTEN:		PrintString(4 + dx, y, "SHOOTTOFRIGHTEN ");		break;
						case MANOEUVRE_SHOOTTOOEARLY:		PrintString(4 + dx, y, "SHOOTTOOEARLY ");		break;
						case MANOEUVRE_GAINHEIGHT:			PrintString(4 + dx, y, "GAINHEIGHT ");			break;
						case MANOEUVRE_LAGROLL:				PrintString(4 + dx, y, "LAGROLL ");				break;
						case MANOEUVRE_EXTENSION:			PrintString(4 + dx, y, "EXTENSION ");			break;
						case MANOEUVRE_DIVINGSPIN:			PrintString(4 + dx, y, "DIVINGSPIN ");			break;
						case MANOEUVRE_REVERSETURN:			PrintString(4 + dx, y, "REVERSETURN ");			break;
						case MANOEUVRE_SELFASBAIT:			PrintString(4 + dx, y, "SELFASBAIT ");			break;
						case MANOEUVRE_JINK:				PrintString(4 + dx, y, "JINK ");				break;
						case MANOEUVRE_BREAKTURN:			PrintString(4 + dx, y, "BREAKTURN ");			break;
						case MANOEUVRE_LAZYTURN:			PrintString(4 + dx, y, "LAZYTURN ");			break;
						case MANOEUVRE_BREAKLOW:			PrintString(4 + dx, y, "BREAKLOW ");			break;
						case MANOEUVRE_BREAKHIGH:			PrintString(4 + dx, y, "BREAKHIGH ");			break;
						case MANOEUVRE_BREAK90:				PrintString(4 + dx, y, "BREAK90 ");				break;
						case MANOEUVRE_HIGBARRELROLL:		PrintString(4 + dx, y, "HIGBARRELROLL ");		break;
						case MANOEUVRE_PANICTURN:			PrintString(4 + dx, y, "PANICTURN ");			break;
						case MANOEUVRE_UNBALANCEDFLIGHT:	PrintString(4 + dx, y, "UNBALANCEDFLIGHT ");	break;
						case MANOEUVRE_LOWALT:				PrintString(4 + dx, y, "LOWALT ");				break;
						case MANOEUVRE_TURNTOHDGANDPITCH:	PrintString(4 + dx, y, "TURNTOHDGANDPITCH ");	break;
						case MANOEUVRE_ZOOM:				PrintString(4 + dx, y, "ZOOM ");				break;
						case MANOEUVRE_INTERCEPTHIGH:		PrintString(4 + dx, y, "INTERCEPTHIGH ");		break;
						case MANOEUVRE_INTERCEPTLOW:		PrintString(4 + dx, y, "INTERCEPTLOW ");		break;
						case MANOEUVRE_GAINSPEED:			PrintString(4 + dx, y, "GAINSPEED ");			break;
						case MANOEUVRE_HEADONATTACK:		PrintString(4 + dx, y, "HEADONATTACK ");		break;
						case MANOEUVRE_LUFBERRY:			PrintString(4 + dx, y, "LUFBERRY ");			break;
						case MANOEUVRE_STEEPDIVE:			PrintString(4 + dx, y, "STEEPDIVE ");			break;
						case MANOEUVRE_UPANDUNDER:			PrintString(4 + dx, y, "UPANDUNDER ");			break;
						case MANOEUVRE_STALLTURN:			PrintString(4 + dx, y, "STALLTURN ");			break;
						case MANOEUVRE_SLASHINGATTACK:		PrintString(4 + dx, y, "SLASHINGATTACK ");		break;
						case MANOEUVRE_CLIMBTURN:			PrintString(4 + dx, y, "CLIMBTURN ");			break;
						case MANOEUVRE_ROLL360:				PrintString(4 + dx, y, "ROLL360 ");				break;
						case MANOEUVRE_STRAFFE:				PrintString(4 + dx, y, "STRAFFE ");				break;
						case MANOEUVRE_FLYTHROUGHCLOUD:		PrintString(4 + dx, y, "FLYTHROUGHCLOUD ");		break;
						case MANOEUVRE_REGROUP:				PrintString(4 + dx, y, "REGROUP ");				break;
						case MANOEUVRE_SPINRECOVERY:		PrintString(4 + dx, y, "SPINRECOVERY ");		break;
						case MANOEUVRE_COLLISIONAVOIDANCE:	PrintString(4 + dx, y, "COLLISIONAVOIDANCE ");	break;
						case MANOEUVRE_COLLIDE:				PrintString(4 + dx, y, "COLLIDE ");				break;
						case MANOEUVRE_DISENGAGED:			PrintString(4 + dx, y, "DISENGAGED ");			break;
					}

					if((foll->ai.unfriendly) && (foll->ai.unfriendly->Status.size == AIRSTRUCSIZE))
					{
						switch(AirStrucPtr(foll->ai.unfriendly)->classtype->visible)
						{
							case SPIT:		PrintString(20 + dx, y, " SPIT ");	break;
							case HURR:		PrintString(20 + dx, y, " HURR ");	break;
							case ME109:		PrintString(20 + dx, y, " M109 ");	break;
							case ME110:		PrintString(20 + dx, y, " M110 ");	break;
							case JU87:		PrintString(20 + dx, y, " JU87 ");	break;
							case DEF:		PrintString(20 + dx, y, " DEFI ");	break;
							case BRISTO:	PrintString(20 + dx, y, " BLEN ");	break;
							case JU88:		PrintString(20 + dx, y, " JU88 ");	break;
							case HE11:		PrintString(20 + dx, y, " H111 ");	break;
							case DO17:		PrintString(20 + dx, y, " DO17 ");	break;
							case JU52:		PrintString(20 + dx, y, " HE59 ");	break;
						}
						PrintVar(25 + dx, y, " %.0f ", FP(AirStrucPtr(foll->ai.unfriendly)->formpos));
					}
					else
						PrintString(20 + dx, y, " ---- -- ");
					
					if((Trans_Obj.View_Object) && (ItemPtr(foll) == Trans_Obj.View_Object->trackeditem2))
						PrintString(28 + dx, y, "* ");
					else
						PrintString(28 + dx, y, "  ");

					int totalammo = 0;

					for(index = 0; index < 6; index++)	
					{
						weapon = SHAPE.GetWeaponLauncher(foll,index,xpos,ypos,zpos,mvel,mdelay,mburst,LT_BULLET);
						if((weapon)	&& (weapon->LoadedStores > 0))
							totalammo += weapon->LoadedStores;						
					}											
					PrintVar(30 + dx, y, "%.0f ", FP(totalammo));

					y++;
				}
				PrintString(dx, y, "                                ");

		}
#endif

#ifdef PRINT_ROUTE
	if(!(Persons2::PlayerSeenAC->fly.pModel->FrameCount & 0x0f))
	{

		AirStrucPtr plyr = Persons2::PlayerSeenAC;

		int hour = plyr->timeofday / (60 * 60 * 100);
		int mins = (plyr->timeofday - hour * 60 * 60 * 100) / (60 * 100);
		int secs = (plyr->timeofday - hour * 60 * 60 * 100 - mins * 60 * 100) / 100;
		PrintVar(70, 0, " %.0f::", FP(hour));
		PrintVar(74, 0,  "%.0f::", FP(mins));
		PrintVar(77, 0,  "%.0f ", FP(secs));

		if((plyr->waypoint) && (plyr->waypoint->ETA))
		{
			plyr->InterceptandRangeFindDesPosAndVel();
			PrintVar(50, 2, "%.2f ", FP(plyr->waypoint->ETA / 360000.0));
			PrintVar(55, 2, "%.0f ", FP(plyr->Range / 100));
			PrintVar(62, 2, "%.0f ", FP(plyr->waypoint->wpname));
			PrintVar(65, 2, "%.0f ", FP(UWord(plyr->HdgIntercept) / 182));
			PrintVar(70, 2, "%.0f ", FP((plyr->waypoint->ETA - plyr->timeofday) / 100));
			if(plyr->waypoint->ETA != plyr->timeofday)
				PrintVar(75, 2, "%.0f ", FP(plyr->Range / (plyr->waypoint->ETA - plyr->timeofday)));

			if(plyr->waypoint->next)
			{
				plyr->InterceptandRange(&plyr->waypoint->World, &plyr->waypoint->next->World);
				PrintVar(50, 3, "%.2f ", FP(plyr->waypoint->next->ETA / 360000.0));
				PrintVar(55, 3, "%.0f ", FP(plyr->Range / 100));
				PrintVar(62, 3, "%.0f ", FP(plyr->waypoint->next->wpname));
				PrintVar(65, 3, "%.0f ", FP(UWord(plyr->HdgIntercept) / 182));
				PrintVar(70, 3, "%.0f ", FP((plyr->waypoint->next->ETA - plyr->waypoint->ETA) / 100));
				if(plyr->waypoint->next->ETA != plyr->waypoint->ETA)
					PrintVar(75, 3, "%.0f ", FP(plyr->Range / (plyr->waypoint->next->ETA - plyr->waypoint->ETA)));

				if(plyr->waypoint->next->next)
				{
					plyr->InterceptandRange(&plyr->waypoint->next->World, &plyr->waypoint->next->next->World);
					PrintVar(50, 4, "%.2f ", FP(plyr->waypoint->next->next->ETA / 360000.0));
					PrintVar(55, 4, "%.0f ", FP(plyr->Range / 100));
					PrintVar(62, 4, "%.0f ", FP(plyr->waypoint->next->next->wpname));
					PrintVar(65, 4, "%.0f ", FP(UWord(plyr->HdgIntercept) / 182));
					PrintVar(70, 4, "%.0f ", FP((plyr->waypoint->next->next->ETA - plyr->waypoint->next->ETA) / 100));
					if(plyr->waypoint->next->next->ETA - plyr->waypoint->next->ETA)
						PrintVar(75, 4, "%.0f ", FP(plyr->Range / (plyr->waypoint->next->next->ETA - plyr->waypoint->next->ETA)));
				}
			}
		}
		int count = 0;
		for(AirStrucPtr ac = AirStrucPtr(plyr->ACList); ac; ac = AirStrucPtr(ac->nextmobile))
			if(ac->movecode == AUTO_NOPPILOT)
				count++;
		PrintVar(65, 15, "A_NOP %.0f ", FP(count));
		PrintVar(65, 16, "Total %.0f ", FP(Persons3::SagExpansionCounter::totalexpanded));
		PrintVar(65, 17, "SptA %.0f ", FP(Persons3::sagexpcounts[PT_SPIT_A].numactive));
		PrintVar(74, 17, "%.0f ", FP(Persons3::sagexpcounts[PT_SPIT_A].currenttriggerrange * 0.01));
		PrintVar(65, 18, "SptB %.0f ", FP(Persons3::sagexpcounts[PT_SPIT_B].numactive));
		PrintVar(74, 18, "%.0f ", FP(Persons3::sagexpcounts[PT_SPIT_B].currenttriggerrange * 0.01));
		PrintVar(65, 19, "HurA %.0f ", FP(Persons3::sagexpcounts[PT_HURR_A].numactive));
		PrintVar(74, 19, "%.0f ", FP(Persons3::sagexpcounts[PT_HURR_A].currenttriggerrange * 0.01));
		PrintVar(65, 20, "HurB %.0f ", FP(Persons3::sagexpcounts[PT_HURR_B].numactive));
		PrintVar(74, 20, "%.0f ", FP(Persons3::sagexpcounts[PT_HURR_B].currenttriggerrange * 0.01));
		PrintVar(65, 21, "B109 %.0f ", FP(Persons3::sagexpcounts[PT_ME109].numactive));
		PrintVar(74, 21, "%.0f ", FP(Persons3::sagexpcounts[PT_ME109].currenttriggerrange * 0.01));
		PrintVar(65, 22, "B110 %.0f ", FP(Persons3::sagexpcounts[PT_ME110].numactive));
		PrintVar(74, 22, "%.0f ", FP(Persons3::sagexpcounts[PT_ME110].currenttriggerrange * 0.01));
		PrintVar(65, 23, "Ju87 %.0f ", FP(Persons3::sagexpcounts[PT_JU87].numactive));
		PrintVar(74, 23, "%.0f ", FP(Persons3::sagexpcounts[PT_JU87].currenttriggerrange * 0.01));
		PrintVar(65, 24, "Bomb %.0f ", FP(Persons3::sagexpcounts[PT_DO17].numactive));
		PrintVar(74, 24, "%.0f ", FP(Persons3::sagexpcounts[PT_DO17].currenttriggerrange * 0.01));

		int numRAF = 0;		int comRAF = 0;
		int numLUF = 0;		int comLUF = 0;
		for(int i = 0; i < ACARRAYSIZE; i++)
			if(ACArray[i])
				if(ACArray[i]->nationality == NAT_RAF)
				{
					numRAF += CountSquadronSize(ACArray[i]);
					if((ACArray[i]->movecode == AUTO_COMBAT) || (ACArray[i]->movecode == AUTO_PRECOMBAT) || (ACArray[i]->movecode == AUTOSAG_TRACKEXPCOMBAT))
						comRAF += CountSquadronSize(ACArray[i]);
				}
				else
				{
					numLUF += CountSquadronSize(ACArray[i]);
					if((ACArray[i]->movecode == AUTO_COMBAT) || (ACArray[i]->movecode == AUTO_PRECOMBAT) || (ACArray[i]->movecode == AUTOSAG_TRACKEXPCOMBAT))
						comLUF += CountSquadronSize(ACArray[i]);
				}

		PrintVar(50, 6, "RAF %.0f ", FP(numRAF));
		PrintVar(60, 6, "LUF %.0f ", FP(numLUF));
		PrintVar(50, 7, "Com %.0f ", FP(comRAF));
		PrintVar(60, 7, "Com %.0f ", FP(comLUF));
	}
#endif

#ifdef PRINT_DAMAGE
	AirStrucPtr plyr2 = Persons2::PlayerSeenAC;
	AircraftAnimData *adptr = (AircraftAnimData*)plyr2->Anim;
	PrintVar(72,  9, "%.0f ", FP((adptr->ENGINELEFT) / 2.55));
	PrintVar(72, 10, "%.0f ", FP((adptr->CANOPY) / 2.55));
	PrintVar(70, 11, "%.0f ", FP((adptr->LEFTWINGIN) / 2.55));
	PrintVar(74, 11, "%.0f ", FP((adptr->RIGHTWINGIN) / 2.55));
	PrintVar(68, 12, "%.0f ", FP((adptr->LEFTWINGOUT) / 2.55));
	PrintVar(76, 12, "%.0f ", FP((adptr->RIGHTWINGOUT) / 2.55));
	PrintVar(72, 13, "%.0f ", FP((adptr->OTHER) / 2.55));
	PrintVar(72, 14, "%.0f ", FP((adptr->FINLEFT) / 2.55));
	PrintVar(72, 15, "%.0f ", FP((adptr->TAIL) / 2.55));

	if(		(Trans_Obj.View_Object) && (Trans_Obj.View_Object->trackeditem2) 
		&&	(Trans_Obj.View_Object->trackeditem2->Status.size == AIRSTRUCSIZE)
		&&	(!Trans_Obj.View_Object->trackeditem2->Status.deadtime)	)
	{
		AirStrucPtr ac = AirStrucPtr(Trans_Obj.View_Object->trackeditem2);
		if(!ac->fly.numinsag)
		{
			adptr = (AircraftAnimData*)ac->Anim;
			if(		(ac->classtype->visible == ME110) || (ac->classtype->visible == JU88) || (ac->classtype->visible == HE11)
				||	(ac->classtype->visible == DO17) || (ac->classtype->visible == BRISTO)	)
			{
				PrintVar(72, 17, "%.0f ", FP((adptr->CANOPY) / 2.55));
				PrintVar(69, 18, "%.0f ", FP((adptr->ENGINELEFT) / 2.55));
				PrintVar(75, 18, "%.0f ", FP((adptr->ENGINERIGHT) / 2.55));
				PrintVar(70, 19, "%.0f ", FP((adptr->LEFTWINGIN) / 2.55));
				PrintVar(74, 19, "%.0f ", FP((adptr->RIGHTWINGIN) / 2.55));
				PrintVar(68, 20, "%.0f ", FP((adptr->LEFTWINGOUT) / 2.55));
				PrintVar(76, 20, "%.0f ", FP((adptr->RIGHTWINGOUT) / 2.55));
				PrintVar(72, 21, "%.0f ", FP((adptr->OTHER) / 2.55));
				PrintVar(72, 22, "%.0f ", FP((adptr->TAIL) / 2.55));
				PrintVar(70, 23, "%.0f ", FP((adptr->FINLEFT) / 2.55));
				PrintVar(74, 23, "%.0f ", FP((adptr->FINRIGHT) / 2.55));
			}
			else
			{
				PrintVar(72, 17, "%.0f ", FP((adptr->ENGINELEFT) / 2.55));
				PrintVar(72, 18, "%.0f ", FP((adptr->CANOPY) / 2.55));
				PrintVar(70, 19, "%.0f ", FP((adptr->LEFTWINGIN) / 2.55));
				PrintVar(74, 19, "%.0f ", FP((adptr->RIGHTWINGIN) / 2.55));
				PrintVar(68, 20, "%.0f ", FP((adptr->LEFTWINGOUT) / 2.55));
				PrintVar(76, 20, "%.0f ", FP((adptr->RIGHTWINGOUT) / 2.55));
				PrintVar(72, 21, "%.0f ", FP((adptr->OTHER) / 2.55));
				PrintVar(72, 22, "%.0f ", FP((adptr->FINLEFT) / 2.55));
				PrintVar(72, 23, "%.0f ", FP((adptr->TAIL) / 2.55));
			}
		}
	}
#endif

#ifdef  PRINT_BOMBING

	int x = 0;
	for(int i = 0; i < ACARRAYSIZE; i++)
		if((ACArray[i]) && (ACArray[i]->GetLeadAc()->movecode == AUTO_BOMB))
		{
			x += 5;
			int y = 2;

			for(AirStrucPtr leadac = ACArray[i]->GetLeadAc(); leadac; leadac = leadac->fly.nextflight)
				for(AirStrucPtr ac = leadac; ac; ac = ac->Follower())
				{
					PrintVar(x, y, " %.0f ", FP(ac->ai.ManStep));
					y++;
				}
		}

#endif

#ifdef  PRINT_COMBATSQUADRONS
		int y = 0;
		for(int i = 0; i < ACARRAYSIZE; i++)
			if((ACArray[i]) && (ACArray[i]->ai.unfriendly) && (ACArray[i]->ai.unfriendly->Status.size == AIRSTRUCSIZE))
			{
				PrintVar(0, y, "%.0f  ", FP(i));
				AirStrucPtr group = ACArray[i];
				switch(group->classtype->visible)
				{
					case SPIT:		PrintString(4, y, "SPIT ");	break;
					case HURR:		PrintString(4, y, "HURR ");	break;
					case ME109:		PrintString(4, y, "M109 ");	break;
					case ME110:		PrintString(4, y, "M110 ");	break;
					case JU87:		PrintString(4, y, "JU87 ");	break;
					case DEF:		PrintString(4, y, "DEFI ");	break;
					case BRISTO:	PrintString(4, y, "BLEN ");	break;
					case JU88:		PrintString(4, y, "JU88 ");	break;
					case HE11:		PrintString(4, y, "H111 ");	break;
					case DO17:		PrintString(4, y, "DO17 ");	break;
					case JU52:		PrintString(4, y, "HE59 ");	break;
				}
				PrintVar(9, y, "%.0f  ", FP(CountSquadronSize(group)));
				for(int j = 0; j < ACARRAYSIZE; j++)
					if(ACArray[j] == group->ai.unfriendly)
					{
						PrintVar(12, y, "%.0f  ", FP(j));
						break;
					}

				AirStrucPtr target = AirStrucPtr(group->ai.unfriendly);
				switch(target->classtype->visible)
				{
					case SPIT:		PrintString(16, y, "SPIT ");	break;
					case HURR:		PrintString(16, y, "HURR ");	break;
					case ME109:		PrintString(16, y, "M109 ");	break;
					case ME110:		PrintString(16, y, "M110 ");	break;
					case JU87:		PrintString(16, y, "JU87 ");	break;
					case DEF:		PrintString(16, y, "DEFI ");	break;
					case BRISTO:	PrintString(16, y, "BLEN ");	break;
					case JU88:		PrintString(16, y, "JU88 ");	break;
					case HE11:		PrintString(16, y, "H111 ");	break;
					case DO17:		PrintString(16, y, "DO17 ");	break;
					case JU52:		PrintString(16, y, "HE59 ");	break;
				}

				PrintVar(21, y, "%.0f  ", FP(CountSquadronSize(target)));
				y++;
			}
		PrintString(0, y, "____________________");
#endif

#ifdef PRINT_TRACKEDITEM2
	if((Trans_Obj.View_Object) && (Trans_Obj.View_Object->trackeditem2) && (Trans_Obj.View_Object->trackeditem2->Status.size == AIRSTRUCSIZE))
	{
		AirStrucPtr ac = AirStrucPtr(Trans_Obj.View_Object->trackeditem2);
		if(ac->movecode == AUTO_COMBAT)
			PrintString(0, 24, "COMBAT");
		else if(ac->movecode == AUTO_FOLLOWWP)
			PrintString(0, 24, "FOLLOW");
		else if(ac->movecode == AUTO_PRECOMBAT)
			PrintString(0, 24, "PRECOM");
		else
			PrintString(0, 24, "??????");

		switch(ac->ai.manoeuvre)
		{
			case MANOEUVRE_SELECT:				PrintString(10, 24, "SELECT ");				break;
			case MANOEUVRE_LOOKROUND:			PrintString(10, 24, "LOOKROUND ");			break;
			case MANOEUVRE_WELDEDWINGMAN:		PrintString(10, 24, "WELDEDWINGMAN ");		break;
			case MANOEUVRE_BAILOUT:				PrintString(10, 24, "BAILOUT ");				break;
			case MANOEUVRE_TOPCOVER:			PrintString(10, 24, "TOPCOVER ");			break;
			case MANOEUVRE_FORCETOPCOVER:		PrintString(10, 24, "FORCETOPCOVER ");		break;
			case MANOEUVRE_LINEABREAST:			PrintString(10, 24, "LINEABREAST ");			break;
			case MANOEUVRE_PINCER:				PrintString(10, 24, "PINCER ");				break;
			case MANOEUVRE_MULTIWAVE:			PrintString(10, 24, "MULTIWAVE ");			break;
			case MANOEUVRE_DIVEANDZOOM:			PrintString(10, 24, "DIVEANDZOOM ");			break;
			case MANOEUVRE_LEADPURSUIT:			PrintString(10, 24, "LEADPURSUIT ");			break;
			case MANOEUVRE_LAGPURSUIT:			PrintString(10, 24, "LAGPURSUIT ");			break;
			case MANOEUVRE_SPLITMANOEUVRE:		PrintString(10, 24, "SPLITMANOEUVRE ");		break;
			case MANOEUVRE_HEADON:				PrintString(10, 24, "HEADON ");				break;
			case MANOEUVRE_LINEASTERN:			PrintString(10, 24, "LINEASTERN ");			break;
			case MANOEUVRE_VICATTACK:			PrintString(10, 24, "VICATTACK ");			break;
			case MANOEUVRE_BARRELROLLATTACK:	PrintString(10, 24, "BARRELROLLATTACK ");	break;
			case MANOEUVRE_SCISSORS:			PrintString(10, 24, "SCISSORS ");			break;
			case MANOEUVRE_MILDSCISSORS:		PrintString(10, 24, "MILDSCISSORS ");		break;
			case MANOEUVRE_TURNINGFIGHT:		PrintString(10, 24, "TURNINGFIGHT ");		break;
			case MANOEUVRE_SPLITS:				PrintString(10, 24, "SPLITS ");				break;
			case MANOEUVRE_ZOOMANDDROP:			PrintString(10, 24, "ZOOMANDDROP ");			break;
			case MANOEUVRE_STRAIGHTANDLEVEL:	PrintString(10, 24, "STRAIGHTANDLEVEL ");	break;
			case MANOEUVRE_SPINOUT:				PrintString(10, 24, "SPINOUT ");				break;
			case MANOEUVRE_DIVEFORHOME:			PrintString(10, 24, "DIVEFORHOME ");			break;
			case MANOEUVRE_GOHOME:				PrintString(10, 24, "GOHOME ");				break;
			case MANOEUVRE_MAKEFORFRIENDLY:		PrintString(10, 24, "MAKEFORFRIENDLY ");		break;
			case MANOEUVRE_MOVEAWAY:			PrintString(10, 24, "MOVEAWAY ");			break;
			case MANOEUVRE_ACCIDENTALSPINOUT:	PrintString(10, 24, "ACCIDENTALSPINOUT ");	break;
			case MANOEUVRE_VERTICALLOOP:		PrintString(10, 24, "VERTICALLOOP ");		break;
			case MANOEUVRE_IMMELMANNTURN:		PrintString(10, 24, "IMMELMANNTURN ");		break;
			case MANOEUVRE_IMMELMANN:			PrintString(10, 24, "IMMELMANN ");			break;
			case MANOEUVRE_STAYWITHPREY:		PrintString(10, 24, "STAYWITHPREY ");		break;
			case MANOEUVRE_CLIMBFORHOME:		PrintString(10, 24, "CLIMBFORHOME ");		break;
			case MANOEUVRE_STRAIGHTDIVE:		PrintString(10, 24, "STRAIGHTDIVE ");		break;
			case MANOEUVRE_STANDONTAIL:			PrintString(10, 24, "STANDONTAIL ");			break;
			case MANOEUVRE_SHOOTTOFRIGHTEN:		PrintString(10, 24, "SHOOTTOFRIGHTEN ");		break;
			case MANOEUVRE_SHOOTTOOEARLY:		PrintString(10, 24, "SHOOTTOOEARLY ");		break;
			case MANOEUVRE_GAINHEIGHT:			PrintString(10, 24, "GAINHEIGHT ");			break;
			case MANOEUVRE_LAGROLL:				PrintString(10, 24, "LAGROLL ");				break;
			case MANOEUVRE_EXTENSION:			PrintString(10, 24, "EXTENSION ");			break;
			case MANOEUVRE_DIVINGSPIN:			PrintString(10, 24, "DIVINGSPIN ");			break;
			case MANOEUVRE_REVERSETURN:			PrintString(10, 24, "REVERSETURN ");			break;
			case MANOEUVRE_SELFASBAIT:			PrintString(10, 24, "SELFASBAIT ");			break;
			case MANOEUVRE_JINK:				PrintString(10, 24, "JINK ");				break;
			case MANOEUVRE_BREAKTURN:			PrintString(10, 24, "BREAKTURN ");			break;
			case MANOEUVRE_LAZYTURN:			PrintString(10, 24, "LAZYTURN ");			break;
			case MANOEUVRE_BREAKLOW:			PrintString(10, 24, "BREAKLOW ");			break;
			case MANOEUVRE_BREAKHIGH:			PrintString(10, 24, "BREAKHIGH ");			break;
			case MANOEUVRE_BREAK90:				PrintString(10, 24, "BREAK90 ");				break;
			case MANOEUVRE_HIGBARRELROLL:		PrintString(10, 24, "HIGBARRELROLL ");		break;
			case MANOEUVRE_PANICTURN:			PrintString(10, 24, "PANICTURN ");			break;
			case MANOEUVRE_UNBALANCEDFLIGHT:	PrintString(10, 24, "UNBALANCEDFLIGHT ");	break;
			case MANOEUVRE_LOWALT:				PrintString(10, 24, "LOWALT ");				break;
			case MANOEUVRE_TURNTOHDGANDPITCH:	PrintString(10, 24, "TURNTOHDGANDPITCH ");	break;
			case MANOEUVRE_ZOOM:				PrintString(10, 24, "ZOOM ");				break;
			case MANOEUVRE_INTERCEPTHIGH:		PrintString(10, 24, "INTERCEPTHIGH ");		break;
			case MANOEUVRE_INTERCEPTLOW:		PrintString(10, 24, "INTERCEPTLOW ");		break;
			case MANOEUVRE_GAINSPEED:			PrintString(10, 24, "GAINSPEED ");			break;
			case MANOEUVRE_HEADONATTACK:		PrintString(10, 24, "HEADONATTACK ");		break;
			case MANOEUVRE_LUFBERRY:			PrintString(10, 24, "LUFBERRY ");			break;
			case MANOEUVRE_STEEPDIVE:			PrintString(10, 24, "STEEPDIVE ");			break;
			case MANOEUVRE_UPANDUNDER:			PrintString(10, 24, "UPANDUNDER ");			break;
			case MANOEUVRE_STALLTURN:			PrintString(10, 24, "STALLTURN ");			break;
			case MANOEUVRE_SLASHINGATTACK:		PrintString(10, 24, "SLASHINGATTACK ");		break;
			case MANOEUVRE_CLIMBTURN:			PrintString(10, 24, "CLIMBTURN ");			break;
			case MANOEUVRE_ROLL360:				PrintString(10, 24, "ROLL360 ");				break;
			case MANOEUVRE_STRAFFE:				PrintString(10, 24, "STRAFFE ");				break;
			case MANOEUVRE_FLYTHROUGHCLOUD:		PrintString(10, 24, "FLYTHROUGHCLOUD ");		break;
			case MANOEUVRE_REGROUP:				PrintString(10, 24, "REGROUP ");				break;
			case MANOEUVRE_SPINRECOVERY:		PrintString(10, 24, "SPINRECOVERY ");		break;
			case MANOEUVRE_COLLISIONAVOIDANCE:	PrintString(10, 24, "COLLISIONAVOIDANCE ");	break;
			case MANOEUVRE_COLLIDE:				PrintString(10, 24, "COLLIDE ");				break;
			case MANOEUVRE_DISENGAGED:			PrintString(10, 24, "DISENGAGED ");			break;
		}
	}
#endif

#endif
		
}

void ArtInt::CollisionCheck()
{
	if(_DPlay.Implemented)
		return;
	
	if(CollideListInd <= 0)
	{
		MakeCollisionLists();
		CollideListInd = COLLIDECHECKLISTSIZE;
	}

	CollideListInd--;
	AirStrucPtr ac = CollideCheckList[CollideListInd];
	for(SWord i = 0; i < COLLIDEAGAINSTLISTSIZE; i++)
	{
		AirStrucPtr ac2 = CollideAgainstList[i];
		if((ac) && (ac2) && (ac2 != ac))
			CollisionAvoidance(ac, ac2);
	}
}

void ArtInt::MakeCollisionLists()
{
	if(_DPlay.Implemented)
		return;

	SWord i;
	for(i = 0; i < COLLIDECHECKLISTSIZE; i++)
		CollideCheckList[i] = NULL;

	for(i = 0; i < COLLIDEAGAINSTLISTSIZE; i++)
		CollideAgainstList[i] = NULL;

	AirStrucPtr player = Persons2::PlayerGhostAC;
	MobileItemPtr entry;
	SWord CheckListInd = 0;
	CollideAgainstList[0] = player;
	SWord AgainstListInd = 1;

	for(entry = mobileitem::ACList; entry; entry = entry->nextmobile) 
		if(		(entry != player) && (entry != Persons2::PlayerSeenAC)
			&&	(entry->Distance3DSquared(&player->World) < 50000.0 * 50000.0)	)
		{
			AirStrucPtr ac = AirStrucPtr(entry);

			AgainstListInd++;
			if(AgainstListInd < COLLIDEAGAINSTLISTSIZE)
				CollideAgainstList[AgainstListInd] = ac;

			if(		(ac->movecode == AUTO_COMBAT)
				&&	(ac->ai.manoeuvre != MANOEUVRE_FORCETOPCOVER)
				&&	(ac->ai.manoeuvre != MANOEUVRE_COLLIDE)		)
			{
				CheckListInd++;
				if(CheckListInd < COLLIDECHECKLISTSIZE)
					CollideCheckList[CheckListInd] = ac;
			}
	
			if((CheckListInd >= COLLIDECHECKLISTSIZE) && (AgainstListInd >= COLLIDEAGAINSTLISTSIZE))
				break;
		}

}

void ArtInt::CollisionAvoidance(AirStrucPtr ac1, AirStrucPtr ac2)
{
	if(ac1->movecode != AUTO_COMBAT)
		return;

	FP crudedist = ac1->Distance3DSquared(&ac2->World);
	if(crudedist > 40000 * 40000)
		return;

	FP facing =	  ac1->vel_x * (FP(ac2->World.X) - ac1->World.X)
				+ ac1->vel_y * (FP(ac2->World.Y) - ac1->World.Y)
				+ ac1->vel_z * (FP(ac2->World.Z) - ac1->World.Z);
	if(facing < 0)
		return;

	FP closure =  -	(FP(ac1->vel_x) - ac2->vel_x) * (FP(ac1->World.X) - ac2->World.X)
				  - (FP(ac1->vel_y) - ac2->vel_y) * (FP(ac1->World.Y) - ac2->World.Y)
				  - (FP(ac1->vel_z) - ac2->vel_z) * (FP(ac1->World.Z) - ac2->World.Z);
	if(closure < 0)
		return;
	
	crudedist = FSqrt(crudedist);
	FP crudedist2 = crudedist - (SHAPESTUFF.GetShapePtr(ac1->shape)->Size + SHAPESTUFF.GetShapePtr(ac2->shape)->Size) * 8;
	if(ac2 == Persons2::PlayerGhostAC)
		crudedist2 *= 4;

	FP timetocollide = 10000.0 * crudedist2 * crudedist / closure;
	if(timetocollide > 128)
		return;
	
	{

		ac1->InterceptandRange(ac2);

		SWord breakhigh  = ac1->pitch - ac1->PitchIntercept;
		SWord breakright = ac1->hdg - ac1->HdgIntercept;

		ac1->ai.desiredpitch = ac1->pitch;
		ac1->ai.desiredhdg   = ac1->hdg;

		if(breakhigh > SWord(ANGLES_355Deg))
			ac1->ai.desiredpitch += ANGLES_30Deg;
		else
			ac1->ai.desiredpitch -= ANGLES_30Deg;

		if(breakright > ANGLES_0Deg)
			ac1->ai.desiredhdg += ANGLES_90Deg;
		else
			ac1->ai.desiredhdg -= ANGLES_90Deg;
		
		ac1->ai.manoeuvre = MANOEUVRE_COLLISIONAVOIDANCE;
		ac1->ai.ManStep = 0;
		if(ac2->classtype->aerobaticfactor == AEROBATIC_LOW)
		{
			ac1->SetManoeuvreTime(400);
			if(ac1->nationality != ac2->nationality)
				ac1->ai.firsttactic = TACTIC_NULL;
		}
		else
			ac1->SetManoeuvreTime(50);
	}
}


void	ArtInt::ExpandMigs(AirStrucPtr placeholder)
{	

		placeholder->Status.Drawn=TRUE;
}

void	ArtInt::ReallyExpandMigs(AirStrucPtr placeholder)
{
}

void	ArtInt::VisibleAcCheck()
{
	{for (int ai=0;ai<ACARRAYSIZE;ai++)
	{
		AirStruc* Eye=ACArray[ai];
		assert (!Eye||!Eye->fly.numinsag||!Eye->fly.nextflight);
		if(Eye)
		{
			if((Eye->fly.numinsag < 0) || (Eye->fly.numinsag > 16))
				INT3;
			if((Eye->ai.unfriendly) && (Eye->ai.unfriendly->Status.size == AIRSTRUCSIZE))
				NOP;
		}
	}}

	if(MemberListInd <= 0)
	{
		ACArrayInd++;
		if(ACArrayInd >= ACARRAYSIZE)
			ACArrayInd = 0;
		MakeMemberList(ACArray[ACArrayInd]);
		MemberListInd = MEMBERLISTSIZE;

		AirStruc* eye=ACArray[ACArrayInd];
		if(eye)
			if(GroundVisible(eye))
				eye->ai.beenseen = TRUE;
			else
				eye->ai.beenseen = FALSE;
	}
	else 
	{
		AirStrucPtr Eye = ACArray[ACArrayInd];
		MemberListInd--;
		AirStrucPtr Trg = MemberList[MemberListInd];
			assert (!Eye||!Eye->fly.numinsag||!Eye->fly.nextflight);
			assert (!Trg||!Trg->fly.numinsag||!Trg->fly.nextflight);

		if((Eye) && (Trg) && (Eye->nationality != Trg->nationality))
		{
			AirStrucPtr LEye = Eye;


			if( (Eye->fly.expandedsag))
				LEye = Eye->fly.expandedsag;
			AirStrucPtr LTrg = Trg;
			if( (Trg->fly.expandedsag))
				LTrg = Trg->fly.expandedsag;

			if((LEye) && (LTrg))
			{
				bool breakout = false;
				for(AirStrucPtr leye = LEye; (leye) && (!breakout); leye = leye->fly.nextflight)
					for(AirStrucPtr eye = leye; (eye) && (!breakout); eye = eye->Follower())
						if(		(!eye->Status.deadtime)	&& (eye->movecode != AUTO_NOPPILOT)
							&&	(eye->movecode != AUTOSAG_DESTROYED) && (!eye->AircraftDamaged())
							&&	((eye->movecode != AUTO_COMBAT) && (eye->movecode != AUTO_PRECOMBAT))
							&&	(eye->vel_ > 3 * eye->classtype->minvel / 2)
							&&	((!eye->fly.pModel) || (eye->World.Y > eye->fly.pModel->GroundHeight + FT_100))	)
						{
							if(		((eye != Persons2::PlayerGhostAC) && (eye != Persons2::PlayerSeenAC))
								||	((eye->classtype->visible == ME110) || (eye->classtype->visible == JU87))	)
							{
								for(AirStrucPtr ltrg = LTrg; (ltrg) && (!breakout); ltrg = ltrg->fly.nextflight)
									for(AirStrucPtr trg = ltrg; (trg) && (!breakout); trg = trg->Follower())
										if((!trg->Status.deadtime) && (trg->movecode != AUTO_NOPPILOT) && (trg->movecode != AUTOSAG_DESTROYED))
											if([&]{ bool s = Seen(eye, trg); if (getenv("BOB_TRACE_SEEN")) { static int n = 0; if (n++ < 30 || (n % 40) == 0) fprintf(stderr, "[seen] n=%d eye=%d mc=%d trg=%d range=%d seen=%d\n", n, int(eye->uniqueID.count), int(eye->movecode), int(trg->uniqueID.count), int(eye->Distance3D(&trg->World) / 100), int(s)); } return s; }())
											{
												if (Save_Data.gamedifficulty[GD_TACTICALRANGE])
													OverLay.CancelAccel();

												if((eye != Persons2::PlayerGhostAC) && (eye != Persons2::PlayerSeenAC))
												{
														SpottedUnfriendly(eye, trg);
												}
												else
												{
													VoiceType	theVoice;
													if (eye->nationality == NAT_RAF)
														theVoice = VOICE_REST;
													else
														theVoice = VOICE_LWREST;

													_Radio.TriggerMsg(MESSAGE_STRUC(ChooseSpottedScript(eye, trg), MSG_SPOT, eye, trg, eye).SetVoice(theVoice));
												}
		
												breakout = true;
											}
							}
						}
			}
		}
	}

}

void ArtInt::MakeMemberList(AirStrucPtr ac)
{
	for(SWord i = 0; i < MEMBERLISTSIZE; i++)
	{
		MemberList[i] = NULL;
		Dist2List[i]  = -1;
	}

	if(ac == NULL)
		return;

	AirStrucPtr LeadAc = ac;
	if((ac->fly.numinsag == 0) && (ac->fly.expandedsag))
		LeadAc = ac->fly.expandedsag;

	if(LeadAc->fly.numinsag)
	{
		if(LeadAc->ai.attacker)
			AddToMemberList(LeadAc, LeadAc->ai.attacker, 0);
	}
	else
		for(AirStrucPtr lac = LeadAc; lac; lac = lac->fly.nextflight)
			for(AirStrucPtr fac = lac; fac; fac = fac->Follower())
			{
				if(fac->ai.attacker)
					AddToMemberList(LeadAc, fac->ai.attacker->GetLeadAc(), 0);
			}

	bool slotsavailable = false;
	for(int i = 0; (i < MEMBERLISTSIZE) && (!slotsavailable); i++)
		if(Dist2List[i] != 0)
			slotsavailable = true;

	if(slotsavailable)
	{
		for(int i = 0; i < ACARRAYSIZE; i++)
		{
			AirStrucPtr trg = ACArray[i];
			if((trg) && (trg->nationality != ac->nationality))
				if((!trg->ai.attacker) || (!trg->IsOutNumberedBy(1.0)))
					if((trg->vel_ > 100000) || (!LeadAc->CheckForWeapon(LT_BOMB)))
					{
						float dist2 = ac->Distance3DSquared(&trg->World);
						if(dist2 < 1500000.0 * 1500000.0)
							AddToMemberList(LeadAc, trg, dist2);
					}
		}
	}
}

void ArtInt::AddToMemberList(AirStrucPtr eye, AirStrucPtr ac, float dist2)
{
	for(SWord i = 0; i < MEMBERLISTSIZE; i++)
		if(ac == MemberList[i])
			return;	

	AirStrucPtr grouplead = eye;
	while(grouplead->fly.leadflight)
		grouplead = grouplead->fly.leadflight;
	if((!grouplead->fly.numinsag) && (grouplead->fly.expandedsag))
		grouplead = grouplead->fly.expandedsag;
		
	AirStrucPtr trglead = ac;
	while((trglead->fly.leadflight) && (trglead->classtype->aerobaticfactor == trglead->fly.leadflight->classtype->aerobaticfactor))
		trglead = trglead->fly.leadflight;
	if((!trglead->fly.numinsag) && (trglead->fly.expandedsag))
		trglead = trglead->fly.expandedsag;
	if(		(grouplead->ai.spottedunfriendly[0] == trglead) || (grouplead->ai.spottedunfriendly[1] == trglead)
		||	(grouplead->ai.spottedunfriendly[2] == trglead) || (grouplead->ai.spottedunfriendly[3] == trglead)	)
		return;

	if(((Dist2List[0] == -1) || (dist2 < Dist2List[0])) && (!ac->IsOutNumberedBy(1.0)))
	{
		MemberList[0] = ac;
		Dist2List[0] = dist2;

		for(SWord i = 1; (i < MEMBERLISTSIZE) && (Dist2List[0] != -1); i++)
			if((Dist2List[i] == -1) || (Dist2List[i] > Dist2List[0]))
			{
				AirStrucPtr tempac = MemberList[0];
				float		tempfl = Dist2List[0];
				MemberList[0] = MemberList[i];
				Dist2List[0]  = Dist2List[i];
				MemberList[i] = tempac;
				Dist2List[i]  = tempfl;
			}
	}
}

bool ArtInt::AttackSpareInLeadersGroup(AirStruc* eye)
{
	AirStrucPtr ldr;
	AirStrucPtr ac;
	AirStrucPtr unf = NULL;

	for(ldr = eye->FindFormpos0(); ldr && !unf; ldr = ldr->fly.nextflight)
		for(ac = ldr; ac && !unf; ac = ac->Follower())
			if(		(ac->ai.unfriendly)
				&&	(ac->ai.unfriendly->Status.size == AIRSTRUCSIZE)
				&&	(AirStrucPtr(ac->ai.unfriendly)->nationality != ac->nationality))
					unf = AirStrucPtr(ac->ai.unfriendly);
			
	if(!unf)
		return(false);

	if((unf->fly.numinsag) && (unf->fly.expandedsag))
		unf = unf->fly.expandedsag;

	{
		AirStrucPtr unfldr = unf->FindFormpos0();

		if(unfldr->classtype->aerobaticfactor == AEROBATIC_LOW)
			while((unfldr->fly.nextflight) && (unfldr->fly.nextflight->follower))
				unfldr = unfldr->fly.nextflight;

		unf = NULL;
		for(ldr = unfldr; ldr && !unf; ldr = ldr->fly.nextflight)
			for(ac = ldr; ac && !unf; ac = ac->Follower())
				if((ac->ai.attacker == NULL) && (!ac->Status.deadtime))
					unf = ac;

		if(!unf)
		{
			SLong closestrange;
			for(ldr = unfldr; ldr; ldr = ldr->fly.nextflight)
				for(ac = ldr; ac; ac = ac->Follower())
				{
					SLong range = eye->Distance3D(&ac->World);
					if((ac == unfldr) || (range < closestrange))
					{
						unf = ac;
						closestrange = range;
					}
				}
		}
	}

	SetEngage(eye, unf, MANOEUVRE_SELECT, ANGLES_0Deg, ANGLES_0Deg, FALSE);

	if((unf->ai.unfriendly) && (unf->ai.unfriendly->Status.size == AIRSTRUCSIZE))
	{
		AirStrucPtr trgunf = AirStrucPtr(unf->ai.unfriendly);
		if(trgunf->FindFormpos0() == eye->FindFormpos0())
		{
			if(unf->Distance3DSquared(&trgunf->World) < FP(DANGERRANGE) * FP(DANGERRANGE))
				if(		FP(trgunf->vel_x) * FP(unf->World.X - trgunf->World.X)
					+	FP(trgunf->vel_y) * FP(unf->World.Y - trgunf->World.Y)
					+	FP(trgunf->vel_z) * FP(unf->World.Z - trgunf->World.Z) > 0)
				{
					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_ENGAGETAIL, MSG_STATUSREPORT, eye, unf, trgunf));
					if((trgunf->ai.morale < MORALE_MEDIUM) && (!Math_Lib.rnd(2)))
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_ENGAGETAIL_REPLY, MSG_STATUSREPORT, trgunf, NULL, eye));
				}
				else
					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_ENGAGEBANDIT, MSG_STATUSREPORT, eye, unf, trgunf));
		}
	}
	return(true);
}
	
int		ArtInt::GuessFormationSize(AirStrucPtr caller, AirStrucPtr trg)
{
	return(CountFormationSize(trg));
}

int ArtInt::CountFormationSize(AirStrucPtr trg)
{
	if((trg->fly.expandedsag) && (!trg->fly.numinsag))
		trg = trg->fly.expandedsag;

	while((trg->fly.leadflight) && (trg->Distance3DSquared(&trg->fly.leadflight->World) < FP(HALFVISIBLERANGE) * FP(HALFVISIBLERANGE)))
		trg = trg->fly.leadflight;

	int num = 0;
	for(int i = 0; i < ACARRAYSIZE; i++)
		if((ACArray[i]) && (ACArray[i]->nationality == trg->nationality))
		{
			AirStrucPtr as = ACArray[i];
			while((as->fly.leadflight) && (as->Distance3DSquared(&as->fly.leadflight->World) < FP(HALFVISIBLERANGE) * FP(HALFVISIBLERANGE)))
				as = as->fly.leadflight;

			if(as == trg)
				num += CountSquadronSize(as);
		}

	return(num);

}

int ArtInt::CountSquadronSize(AirStrucPtr trg)
{
	trg = trg->FindFormpos0();
	int num = 0;
	if((trg->fly.numinsag) && (!trg->fly.expandedsag))
		num = trg->SAGCountSquadronSize();
	else
		for(AirStrucPtr ldr = trg->GetLeadAc(); ldr; ldr = ldr->fly.nextflight)
			for(AirStrucPtr ac = ldr; ac; ac = ac->Follower())
					num++;

	return(num);
}
	
bool	ArtInt::SameFlight(AirStrucPtr a,AirStrucPtr b)
{
	if (a && a->Status.size==AIRSTRUCSIZE)
	{
		if (a->leader)	a=*a->leader;
		if (a->fly.leadflight)	a=a->fly.leadflight;
	}
	if (b && a->Status.size==AIRSTRUCSIZE)
	{
		if (b->leader)	b=*b->leader;
		if (b->fly.leadflight)	b=b->fly.leadflight;
	}
	return  (a==b);
}

void	ArtInt::ClearFollowerFormation(AirStrucPtr ac)
{
	if (ac)
		while (ac)
		{
			AirStrucPtr fol=ac;
			while (fol)
			{
				fol->information=IF_OUT_POS;
				fol=*fol->follower;
			}
			ac=ac->fly.nextflight;
		}

}


void	ArtInt::AllEngage(AirStrucPtr leadac)
{
	AutoMoveCodeTypeSelect	m=leadac->movecode;
	AirStrucPtr	w=leadac;
	while(w)
	{
		AirStrucPtr	f=w;
		while (f)
		{
			if(f->movecode == m)
			if((!f->AircraftDamaged()) && (f->classtype->aerobaticfactor != AEROBATIC_LOW))
				Art_Int.AttackSpareInLeadersGroup(f);
			f=*f->follower;
		}
		w=w->fly.nextflight;
	}
}


void	ArtInt::AllBreakOff(AirStrucPtr leadac)
{
	if(leadac->IsUnexpandedSAG())
	{
		Art_Int.BreakOff(leadac);
		return;
	}

	leadac = leadac->FindFormpos0();
	AutoMoveCodeTypeSelect leadersoriginalmovecode = leadac->movecode;

	if(leadac->movecode == AUTO_COMBAT)
	{
		for(AirStrucPtr acflight = leadac; acflight; acflight = acflight->fly.nextflight)
			for(AirStrucPtr ac = acflight; ac; ac = ac->Follower())
				if((ac->movecode == AUTO_COMBAT) && (ac->ai.manoeuvre <= MANOEUVRE_TOPCOVER))
					Art_Int.BreakOff(ac);
	}
	else
	{
		for(AirStrucPtr acflight = leadac; acflight; acflight = acflight->fly.nextflight)
			for(AirStrucPtr ac = acflight; ac; ac = ac->Follower())
				if((ac->movecode == AUTO_COMBAT) || (ac->movecode == leadersoriginalmovecode))
					Art_Int.BreakOff(ac);
	}
}


void ArtInt::BreakOff(AirStrucPtr ac)
{
#if defined(BOB_LINUX)
	{ extern bool bob_fm_fbench_immune(void*); if (bob_fm_fbench_immune((void*)ac)) return; }
#endif
#if defined(BOB_LINUX)
	if ((getenv("BOB_TRACE_FAIWHO") && ac == Manual_Pilot.ControlledAC2) || getenv("BOB_TRACE_GFR")) {
		void* bt[12]; const int n = backtrace(bt, 12); fprintf(stderr, "[faibreak] BreakOff(seat) man=%d movecode=%d:", int(ac->ai.manoeuvre), int(ac->movecode));
		for (int i = 1; i < n; i++) fprintf(stderr, " %p", bt[i]); fprintf(stderr, "\n"); }
#endif
	if (_DPlay.Implemented)
		if (ac->CommsOwner==Persons2::PlayerSeenAC->uniqueID.count)
			_DPlay.AddAIACToPositionList(ac);

	ac->movecode = AUTO_FOLLOWWP;
	ac->information = IF_OUT_POS;
	ac->manoeuvretime = 0;

	ac->SetUnfriendly();
}


bool	ArtInt::OkToAccel()
{
	AirStrucPtr tmp;
	if (Manual_Pilot.ControlledAC2->waypoint==NULL)
	{
		return(false);
	}
	if (Manual_Pilot.ControlledAC2->Status.deadtime)
	{
		return(false);
	}
	for (int i=0;i<ACARRAYSIZE;i++)
	{	
		tmp = ACArray[i];
		if(		(tmp != 0)
			&&	(tmp->movecode == AUTO_COMBAT)
			&&	(tmp->ai.unfriendly)
			&&	(Manual_Pilot.ControlledAC2 != tmp)	)
		{
			tmp->Range = tmp->Distance3D(&Manual_Pilot.ControlledAC2->World);
			if(tmp->Range < 4000000)
				return(false);
		}
	}
	return(true);
}


void ArtInt::PersonalThreatMsg(AirStrucPtr trg, AirStrucPtr agg)
{
	if(		(trg->leader)
		&&	(trg->ai.elementtactics == WELDEDWING)
		&&	(trg->Leader()->ai.unfriendly)
		&&	(trg->Leader()->ai.unfriendly->Status.size==AIRSTRUCSIZE)
		&&	(trg->ai.unfriendly)
		&&	(trg->ai.unfriendly->Status.size==AIRSTRUCSIZE)
		&&	(trg->ai.Unfriendly() == trg->Leader()->ai.Unfriendly())
	)
		_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_NOTCLEAR, MSG_CLEAR, trg, NULL, trg->Leader()));
	else
		if(!trg->AcIsPlayer())
		{
			RndVal rndpc = (RndVal)Math_Lib.rnd(RndValMAX);	
			AirStruc* buddy = trg->FindBuddy();
			if((!buddy) && (trg->nationality == Manual_Pilot.ControlledAC2->nationality) && (Math_Lib.rnd(RndValMAX) < RND10PC))
				buddy = Manual_Pilot.ControlledAC2;

			if(buddy)
				switch(Math_Lib.rnd(3))
				{
					case 0:
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_CLOSEANDFIRING, MSG_PERSONALTHREAT, trg, agg, buddy));	break;
					case 1:
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_THEYARESHOOTING, MSG_PERSONALTHREAT, trg, agg, buddy));	break;
					case 2:
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_AMUNDERATTACK, MSG_PERSONALTHREAT, trg, agg, buddy));	break;
				}
		}
}

bool ArtInt::PersonalThreat(AirStrucPtr trg, AirStrucPtr agg, bool process)
{
	if(trg == Manual_Pilot.ControlledAC2)
	{
		OverLay.CancelAccel();
		return(false);
	}

	if((trg->vel_ < trg->classtype->minvel) || ((trg->fly.pModel) && (trg->World.Y < trg->fly.pModel->GroundHeight + FT_100)))
		return(false);

	if(agg == Manual_Pilot.ControlledAC2)
		agg = Persons2::PlayerGhostAC;

	if(		(!agg) || (!trg)
		||	((trg->Status.size != AIRSTRUCSIZE) || (agg->Status.size != AIRSTRUCSIZE))
		||	((trg->nationality) == (agg->nationality))
		||	(trg->Status.deadtime) || (agg->Status.deadtime)
		||	((agg != Persons2::PlayerGhostAC) && (agg->ai.unfriendly != trg))
		)
		return(false);

	if(trg->classtype->aerobaticfactor == AEROBATIC_LOW)
	{
		trg = trg->FindFormpos0();
		AirStrucPtr escortleader = FindEscort(trg);
		if(escortleader)
			_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_AMUNDERATTACK, MSG_PERSONALTHREAT, trg, trg, escortleader));
		return(false);
	}

	if(		(trg->movecode != AUTO_COMBAT) && (trg->movecode != AUTO_PRECOMBAT)
		&&	(agg->ai.attacker) && (agg->Distance3DSquared(&agg->ai.attacker->World) < FP(WEAPONSRANGE) * FP(WEAPONSRANGE))	)
		return(false);

	PersonalThreatMsg(trg, agg);

	if(agg->classtype->aerobaticfactor == AEROBATIC_LOW)
	{
		if(Math_Lib.rnd(256) < trg->ai.combatskill)
			return(false);

		if((trg->ai.unfriendly) && (trg->ai.unfriendly->Status.size == AIRSTRUCSIZE) && (agg->ai.attacker))
			agg = AirStrucPtr(trg->ai.unfriendly);
	}

	MANOEUVRE manoeuvre = ChooseEvasiveManoeuvre(trg, agg);
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_EVADE")) fprintf(stderr, "[evade] t=%.2f id=%d shot at by %d skill=%d man=%d -> %d\n", double(mobileitem::timeofday) * 0.01, int(trg->uniqueID.count),
	                                   int(agg->uniqueID.count), int(trg->ai.combatskill), int(trg->ai.manoeuvre), int(manoeuvre));
#endif

	if(trg->ai.manoeuvre != manoeuvre)
	{
		if(trg->ai.unfriendly == agg)
		{
			trg->ai.manoeuvre = manoeuvre;
			trg->ai.ManStep   = 0;
			trg->SetManoeuvreTime(0);
		}
		else
			if((trg->movecode == AUTO_COMBAT) || (trg->movecode == AUTO_PRECOMBAT) || (!SpottedUnfriendly(trg, agg)))
			SetEngage(trg, agg, manoeuvre, ANGLES_0Deg, ANGLES_0Deg, FALSE);
	}

	return(true);
}
	
MANOEUVRE ArtInt::ChooseEvasiveManoeuvre(AirStrucPtr trg, AirStrucPtr agg)
{
#if defined(BOB_LINUX)
	{
		extern int bdg_guns_defence(AirStrucPtr, AirStrucPtr);
		const int gd = bdg_guns_defence(trg, agg);
		if (gd >= 0) return MANOEUVRE(gd);
	}
#endif
	if(		(trg->ai.manoeuvre == MANOEUVRE_BAILOUT)
		||	(trg->ai.manoeuvre == MANOEUVRE_PANICTURN)
		||	(trg->ai.manoeuvre == MANOEUVRE_MILDSCISSORS)
		||	(trg->ai.manoeuvre == MANOEUVRE_JINK)
		||	(trg->ai.manoeuvre == MANOEUVRE_HIGBARRELROLL)
		||	(trg->ai.manoeuvre == MANOEUVRE_REVERSETURN)
		||	(trg->ai.manoeuvre == MANOEUVRE_SCISSORS)
		||	(trg->ai.manoeuvre == MANOEUVRE_BREAKTURN)
		||	(trg->ai.manoeuvre == MANOEUVRE_BREAKHIGH)
		||	(trg->ai.manoeuvre == MANOEUVRE_BREAKLOW)
		||	(trg->ai.manoeuvre == MANOEUVRE_BREAK90)	
		||	(trg->ai.manoeuvre == MANOEUVRE_DIVINGSPIN)	
		||	(trg->ai.manoeuvre == MANOEUVRE_SPLITS)	
		||	(trg->ai.manoeuvre == MANOEUVRE_CLIMBTURN)
		||	(trg->ai.manoeuvre == MANOEUVRE_UNBALANCEDFLIGHT)
		||	(trg->ai.manoeuvre == MANOEUVRE_STEEPDIVE)	
		||	(trg->ai.manoeuvre == MANOEUVRE_ZOOM)	
		||	(trg->ai.manoeuvre == MANOEUVRE_STALLTURN)
		||	(trg->ai.manoeuvre == MANOEUVRE_LAZYTURN)
		||	(trg->ai.manoeuvre == MANOEUVRE_STRAIGHTDIVE)	)
		return(trg->ai.manoeuvre);

#if defined(BOB_LINUX)
	{
		extern int bdg_bfm_pick(AirStrucPtr, AirStrucPtr, bool);
		const int sm = bdg_bfm_pick(trg, agg, true);
		if (sm >= 0) return MANOEUVRE(sm);
	}
#endif
	if(trg->ai.combatskill < 30)
		return(trg->ai.manoeuvre);

	bool choosegood = false;
	bool choosebad  = false;

	int rnd = Math_Lib.rnd(65536);
	int goodval = 65536 - trg->ai.combatskill * trg->ai.combatskill;
	int badval  = (256 - trg->ai.combatskill) * (256 - trg->ai.combatskill);

	if(rnd > goodval)
		choosegood = true;
	else if(rnd < badval)
		choosebad = true;

	if(agg->classtype->aerobaticfactor == AEROBATIC_LOW)
	{
		switch(Math_Lib.rnd(4))
		{
			case 0:	return(MANOEUVRE_HIGBARRELROLL);
			case 1:	return(MANOEUVRE_BREAKHIGH);
			case 2:	return(MANOEUVRE_BREAKLOW);
			case 3:	return(MANOEUVRE_BREAK90);
		}
		INT3;
	}

	if((trg->classtype->visible == SPIT) || (trg->classtype->visible == HURR))
	{
		if(choosegood)
			switch(Math_Lib.rnd(5))
			{
				case 0:	return(MANOEUVRE_DIVINGSPIN);
				case 1:	return(MANOEUVRE_HIGBARRELROLL);
				case 2:	return(MANOEUVRE_SPLITS);
				case 3:
				case 4:	return(MANOEUVRE_CLIMBTURN);
			}
		else if(choosebad)
			switch(Math_Lib.rnd(4))
			{
				case 0:	return(MANOEUVRE_SCISSORS);
				case 1:	return(MANOEUVRE_REVERSETURN);
				case 2:	return(MANOEUVRE_JINK);
				case 3:	return(MANOEUVRE_BREAKTURN);
			}
		else
			switch(Math_Lib.rnd(5))
			{
				case 0:	return(MANOEUVRE_BREAKLOW);
				case 1:	return(MANOEUVRE_BREAKHIGH);
				case 2:	return(MANOEUVRE_BREAK90);
				case 3:	return(MANOEUVRE_PANICTURN);
				case 4:	return(MANOEUVRE_UNBALANCEDFLIGHT);
			}
		INT3;
	}

	if((trg->classtype->visible == ME109) || (trg->classtype->visible == ME110))
	{
		if(choosegood)
			switch(Math_Lib.rnd(3))
			{
				case 0:	
				case 1:	if(agg->World.Y > trg->World.Y)		return(MANOEUVRE_ZOOM);
						else								return(MANOEUVRE_STEEPDIVE);
				case 2:	return(MANOEUVRE_HIGBARRELROLL);
			}
		else if(choosebad)
			switch(Math_Lib.rnd(5))
			{
				case 0:	return(MANOEUVRE_SCISSORS);
				case 1:	return(MANOEUVRE_REVERSETURN);
				case 2:	return(MANOEUVRE_JINK);
				case 3:	return(MANOEUVRE_BREAKTURN);
				case 4:	return(MANOEUVRE_STALLTURN);
			}
		else
			switch(Math_Lib.rnd(5))
			{
				case 0:	return(MANOEUVRE_BREAKLOW);
				case 1:	return(MANOEUVRE_BREAKHIGH);
				case 2:	return(MANOEUVRE_BREAK90);
				case 3:	return(MANOEUVRE_PANICTURN);
				case 4:	return(MANOEUVRE_STEEPDIVE);
			}
		INT3;
	}

	{
		if(choosegood)
			switch(Math_Lib.rnd(2))
			{
				case 0:	return(MANOEUVRE_DIVEFORHOME);
				case 1:	return(MANOEUVRE_STEEPDIVE);
			}
		else if(choosebad)
			switch(Math_Lib.rnd(3))
			{
				case 0:	return(MANOEUVRE_LAZYTURN);
				case 1:	return(MANOEUVRE_STRAIGHTDIVE);
				case 2:	return(MANOEUVRE_BAILOUT);
			}
		else
			switch(Math_Lib.rnd(3))
			{
				case 0:	return(MANOEUVRE_MILDSCISSORS);
				case 1:	return(MANOEUVRE_STALLTURN);
				case 2:	return(MANOEUVRE_REVERSETURN);
			}
		INT3;
	}

}


void	FormationItem::BreakForm()
{

	FormationItemPtr	replacement=NULL;
	replacement=follower;
	bool	gottrain=false;
	FormationItemPtr	user=NULL;
	if (leader)
	{
		user=leader;

		while (user && user->follower!=this)
			user=user->follower;
		if (!user && movecode==AUTO_NOPPILOT)
			return;
		assert(user&&"not member of leaders convoy!");
		user->follower=replacement;
		if (replacement && gottrain)
			while (replacement)
			{
				replacement->movecode=AUTO_NOPPILOT;
				replacement=replacement->follower;
			}
	}
	else
	{
		if	(replacement)
		{
			replacement->formpos=formpos;
			replacement->leader=NULL;
			leader=replacement;
		}
		user=follower;
		while (user)
		{
			if (user->leader==this)
				user->leader=replacement;
			if (gottrain)
				user->movecode=AUTO_NOPPILOT;
			user=user->follower;
		}
	}
	movecode=AUTO_NOPPILOT;
}

void	AirStruc::BreakForm()
{
	DoAllSAGChecks();

	if(fly.numinsag)
	{
		INT3;
		SAGBreakForm();
		DoAllSAGChecks();
		return;
	}

	if(this == Manual_Pilot.ControlledAC2)
		OverLay.CancelAccel();

	if(this == Persons2::PlayerSeenAC)
		Persons2::PlayerGhostAC->BreakForm();

	if(ShouldDumpAndRun(false, true))
		DumpAndRun();


	AirStrucPtr	replacement = NULL;
	if(fly.nextflight)
		replacement = fly.nextflight;
	if(follower)
		replacement = *follower;

	if(replacement)
	{
		if(replacement->leader == this)
			replacement->leader = NULL;
		if(replacement->fly.leadflight == this)
			replacement->fly.leadflight = NULL;
		if((!formpos) || (((formpos & 0xf0) == 0) && ((replacement->formpos & 0xf0) != 0)))
			replacement->formpos = formpos;
		if((replacement->fly.nextflight == NULL) && (fly.nextflight!=replacement))
			replacement->fly.nextflight = fly.nextflight;
		replacement->information = IF_OUT_POS;
		replacement->manoeuvretime = 0;
	}

	AirStrucPtr newtarg = NULL;
	AirStrucPtr atarg   = NULL;
	for(AirStrucPtr lead = FindFormpos0(); (lead) && (!newtarg); lead = lead->fly.nextflight)
		for(AirStrucPtr foll = lead; (foll) && (!newtarg); foll = foll->Follower())
			if(foll != this)
				if((!foll->ai.attacker) && (!foll->Status.deadtime))
					newtarg = foll;
				else 
					atarg = foll;

	if(!newtarg)
		newtarg = atarg;

	for(AirStrucPtr nf = FindFormpos0(); nf; nf = nf->fly.nextflight)
		for(AirStrucPtr ac = nf; ac; ac = ac->Follower())
		{
			if(ac->leader == this)
			{
				ac->leader = replacement;
				ac->information = IF_OUT_POS;
				ac->manoeuvretime = 0;
			}
			
			if(ac->fly.leadflight == this)
			{
				ac->fly.leadflight = replacement;
				ac->information = IF_OUT_POS;
				ac->manoeuvretime = 0;
			}

			if(ac->follower == this)
				ac->follower = replacement;

			if(ac->fly.nextflight == this)
				ac->fly.nextflight = replacement;
		}

	leader          = NULL;
	follower        = NULL;
	fly.leadflight  = NULL;
	fly.nextflight  = NULL;
	if(ai.unfriendly)
	{
		if((ai.unfriendly->Status.size == AIRSTRUCSIZE) && (AirStrucPtr(ai.unfriendly)->ai.attacker == this))
			AirStrucPtr(ai.unfriendly)->ai.attacker = NULL;
		ai.unfriendly = NULL;
	}
	if(ai.attacker)
	{
		ai.attacker->ai.unfriendly = NULL;
		ai.attacker = NULL;
	}

	for(int i = 0; i < ArtInt::ACARRAYSIZE; i++)
		if(ArtInt::ACArray[i])
		{
			AirStrucPtr leadac = ArtInt::ACArray[i];
			AirStrucPtr realleadac = leadac;
			if((leadac->fly.numinsag) && (leadac->fly.expandedsag))
				realleadac = leadac->fly.expandedsag;

			for(AirStrucPtr nf = realleadac; nf; nf = nf->fly.nextflight)
				for(AirStrucPtr ac = nf; ac; ac = ac->Follower())
				{
					if(ac->fly.leadflight == this)
					{
						ac->fly.leadflight = replacement;
						ac->information = IF_OUT_POS;
						ac->manoeuvretime = 0;
					}

					if(ac->ai.unfriendly == this)
						ac->ai.unfriendly = NULL;
				}
		}

	for(int i = 0; i < ArtInt::ACARRAYSIZE; i++)
		if(ArtInt::ACArray[i])
		{
			AirStrucPtr leadac = ArtInt::ACArray[i];
			AirStrucPtr realleadac = leadac;
			if((leadac->fly.numinsag) && (leadac->fly.expandedsag))
				realleadac = leadac->fly.expandedsag;

			if(formpos == 0)
				if(this == realleadac)
				{
					if(realleadac == leadac)
						ArtInt::ACArray[i] = replacement;
					else
					{
						leadac->fly.expandedsag = replacement;
						leadac->information = IF_OUT_POS;
						leadac->manoeuvretime = 0;

						if(replacement == NULL)
						{
							fly.expandedsag = NULL;
							leadac->SAGDeathSequenceOverride(AUTOSAG_DESTROYED);
						}

						assert(replacement||(leadac->movecode&-2)!=AUTOSAG_TRACKEXPFOLLOW);
					}
					if((realleadac != leadac) && (!leadac->fly.expandedsag) && (leadac->movecode != AUTOSAG_DESTROYED))
						INT3;
				}
		}

	fly.expandedsag = NULL;
	formpos = FormationIndex(0);
	DoAllSAGChecks();

}

void AirStruc::SAGBreakForm()
{
	DoAllSAGChecks();

	if(!fly.numinsag)
	{
		INT3;
		BreakForm();
		DoAllSAGChecks();
		return;
	}

	for(int i = 0; i < ArtInt::ACARRAYSIZE; i++)
		if(ArtInt::ACArray[i])
		{
			AirStrucPtr sag = ArtInt::ACArray[i];
			if(sag->ai.unfriendly == this)
			{
				sag->ai.unfriendly = NULL;
				if(!sag->fly.expandedsag)
				{
					sag->movecode = AUTOSAG_FOLLOWWP;
					sag->information = IF_OUT_POS;
					sag->manoeuvretime = 0;
				}
			}
			if(sag->ai.attacker == this)
				sag->ai.attacker = NULL;
			if(sag->fly.leadflight == this)
			{
				sag->fly.leadflight = fly.leadflight;
				sag->information = IF_OUT_POS;
				if(sag->fly.expandedsag)
					if(sag->fly.expandedsag->fly.leadflight == this)
					{
						sag->fly.expandedsag->fly.leadflight = fly.leadflight;
						sag->fly.expandedsag->information = IF_OUT_POS;
					}
			}

			for(AirStrucPtr l = sag->fly.expandedsag; l; l = l->fly.nextflight)
				for(AirStrucPtr f = l; f; f = f->Follower())
					if(f->ai.unfriendly == this)
						f->ai.unfriendly = NULL;
		}

	ai.unfriendly = NULL;
	for(int i = 0; i < 4; i++)
		ai.spottedunfriendly[i] = NULL;
	ai.attacker = NULL;
	fly.leadflight = NULL;
	fly.nextflight = NULL;

	DoAllSAGChecks();
}

bool AirStruc::ShouldDumpAndRun(bool FromSpot, bool FromKill, AirStrucPtr Enemy)
{
	if(!Persons2::PlayerGhostAC->fly.expandedsag)
		return(false);

	bool retval = false;

	if(FromSpot)
	{
		if((classtype->visible == JU87) && (Enemy))
		{
			AirStrucPtr lead = this;
			while(lead->fly.leadflight)
				lead = lead->fly.leadflight;
			if((lead->fly.expandedsag) && (!lead->fly.numinsag))
				lead = lead->fly.expandedsag;

			bool gotescort = false;
			for(int i = 0; i < ArtInt::ACARRAYSIZE; i++)
				if(		(ArtInt::ACArray[i]) && (ArtInt::ACArray[i]->fly.leadflight == lead)
					&&	(ArtInt::ACArray[i]->classtype->aerobaticfactor == AEROBATIC_HIGH)	)
				{
					gotescort = true;
					break;
				}

			if(gotescort)
			{
				FP pointingtowards =	FP(Enemy->vel_x) * FP(World.X - Enemy->World.X)
									+	FP(Enemy->vel_y) * FP(World.Y - Enemy->World.Y)
									+	FP(Enemy->vel_z) * FP(World.Z - Enemy->World.Z);
				if(pointingtowards > 0.0)
				{
					FP chancestay = Distance3D(&Enemy->World) / 8888.0 + ai.morale / 51.0;
					if(Math_Lib.rnd(100) > chancestay)
						retval = true;
				}
			}
		}
	}
	else if(FromKill)
	{
		if(classtype->aerobaticfactor == AEROBATIC_LOW)
		{
			WayPointPtr ip = waypoint->FindWP(WPNAME_IP);
			if((ip) && (ip->wpname == WPNAME_IP) && (ip->target))
			{
				AirStrucPtr lead = FindFormpos0();
				if(lead->fly.leadflight)
					lead = lead->fly.leadflight;
				else if(!lead->fly.numinsag)
					lead = lead->fly.expandedsag;

				int numstart = lead->fly.numinsag;
				int numleft = Art_Int.CountSquadronSize(lead);
				for(int i = 0; i < ArtInt::ACARRAYSIZE; i++)
					if((ArtInt::ACArray[i]) && (ArtInt::ACArray[i]->fly.leadflight == lead))
					{
						numstart += ArtInt::ACArray[i]->fly.numinsag;
						numleft  += Art_Int.CountSquadronSize(ArtInt::ACArray[i]);
					}

				FP percentstay = 70.0 + Distance3D(&ip->target->World) / 8000.0 - ai.morale / 25.5;
				if(100.0 * numleft > percentstay * numstart)
					retval = true;
			}
		}
		else if(classtype->visible == JU87)
		{
			WayPointPtr ip = waypoint->FindWP(WPNAME_IP);
			if((ip) && (ip->wpname == WPNAME_IP) && (ip->target))
			{
				AirStrucPtr lead = FindFormpos0();
				if(lead->fly.leadflight)
					lead = lead->fly.leadflight;
				else if(!lead->fly.numinsag)
					lead = lead->fly.expandedsag;

				int numstart = lead->fly.numinsag;
				int numleft = Art_Int.CountSquadronSize(lead);
				for(int i = 0; i < ArtInt::ACARRAYSIZE; i++)
					if((ArtInt::ACArray[i]) && (ArtInt::ACArray[i]->fly.leadflight == lead))
					{
						numstart += ArtInt::ACArray[i]->fly.numinsag;
						numleft  += Art_Int.CountSquadronSize(ArtInt::ACArray[i]);
					}

				FP percentstay = 70.0 + Distance3D(&ip->target->World) / 8000.0 - ai.morale / 25.5;
				if(100.0 * numleft > percentstay * numstart)
					retval = true;
			}
		}
	}

	return(retval);
}

void AirStruc::DumpAndRun()
{
	AirStrucPtr lead = this;
	while(lead->fly.leadflight)
		lead = lead->fly.leadflight;
	if((lead->fly.expandedsag) && (!lead->fly.numinsag))
		lead = lead->fly.expandedsag;

	AirStrucPtr callee = NULL;

	for(int i = 0; i < ArtInt::ACARRAYSIZE; i++)
		if((ArtInt::ACArray[i]) && ((ArtInt::ACArray[i] == lead) || (ArtInt::ACArray[i]->fly.leadflight == lead)))
		{
			AirStrucPtr leader = ArtInt::ACArray[i];
			if(leader->fly.expandedsag)
				leader = leader->fly.expandedsag;

			for(AirStrucPtr ld = leader; ld; ld = ld->fly.nextflight)
				for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
				{
					WorldStuff*	worldptr = mobileitem::currworld;
					Trans_Obj.DropAllStores((mobileitem*)ac, *worldptr);
					ac->waypoint = ac->waypoint->FindWP(WPNAME_EscDisperse);
					if(!callee)
						callee = ac;
				}
		}

	_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_DROPBOMBS_L, MSG_FACTOOHOT, lead, NULL, callee));
	_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_ALLGOHOME, MSG_TACTOOHOT, lead, NULL, callee));
}

void	ArtInt::VisibleAAACheck()
{
}

inline const MESSAGE_STRUC& MESSAGE_STRUC::CheckCalleePlayer() const
{
	if (callee==Persons2::PlayerSeenAC)
		callee=Persons2::PlayerGhostAC;
	return *this;
}
inline const MESSAGE_STRUC& MESSAGE_STRUC::CheckCallerPlayer() const
{
	if (caller==Persons2::PlayerSeenAC)
		caller=Persons2::PlayerGhostAC;
	return *this;
}
inline const MESSAGE_STRUC& MESSAGE_STRUC::CheckTargetPlayer() const
{
	if (target==Persons2::PlayerSeenAC)
		target=Persons2::PlayerGhostAC;
	return *this;
}

bool	ArtInt::SendMsgAndCall(const MESSAGE_STRUC& msg,DecisionAI* processor)
{
#ifndef NDEBUG
if(		((msg.caller) && (msg.caller->Status.deadtime))
   ||	((msg.callee) && (msg.callee->Status.deadtime))
   ||	((msg.target) && (msg.target->Status.deadtime))		)
   INT3;
#endif

	msg.CheckCalleePlayer().CheckCallerPlayer().CheckTargetPlayer();

	if (blocking)
	{
		assert (blocking==DoNothing);
		blocking = processor;
		return(true);
	}
	else if((processor->GetMsgOptions() == NULL) || (Save_Data.gamedifficulty[GD_AUTOVECTORING]))
	{
		_Radio.TriggerMsg(msg);
		return(processor->AutoMsgDecision(*msg.callee, msg.target, *msg.caller, this));
	}
	else if (!msg.callee->AcIsPlayer())
	{
		_Radio.TriggerMsg(msg);

		if((msg.callee) && (!msg.callee->uniqueID.commsmove))
			return(processor->AutoMsgDecision(*msg.callee, msg.target, *msg.caller, this));
		else
			return(true);
	}
	else
	{
		OverLay.CancelAccel();
		_Radio.TriggerMsg(msg.SetDecision(processor));
		return(true);
	}
}


bool	DecisionAI::UserMsgDecision(AirStrucPtr callee,ItemBasePtr trg,
		AirStrucPtr caller,ArtInt* artint,MESSAGE_STRUC* PriorityMessage)
{
	return AutoMsgDecision(callee,trg,caller,artint,PriorityMessage);
}


PhraseTables DecisionAI::GetDefaultPhrase(AirStrucPtr callee,ItemBasePtr trg)
{
		#pragma warnmsg ("RadioChat:code commented out")
	Art_Int.blocking=DoNothing;
	OptionRef* msgopts=GetMsgOptions();
	assert(msgopts);

	bool tookaction=AutoMsgDecision(callee,trg,callee,&Art_Int);
	DecisionAI* returnedscript=Art_Int.blocking;
	Art_Int.blocking=NULL;
	if (tookaction)
	{
		assert(returnedscript!=DoNothing && returnedscript!=NULL);
		for (;msgopts->optionmsg!=PHRASE_NULL;msgopts++)
			if (*msgopts->airesult == returnedscript)
				return msgopts->optionmsg;
		if (*msgopts->airesult == returnedscript)
			return msgopts->optionmsg;
		msgopts++;
		for (;msgopts->optionmsg!=PHRASE_NULL;msgopts++)
			if (*msgopts->airesult == returnedscript)
				return msgopts->optionmsg;

		assert(!"Default action taken does not match any user action")

		return	OLDPHRASE_CONTINUE;
	}
	else
	{
		assert(returnedscript==DoNothing || returnedscript==NULL);
		for (;msgopts->optionmsg!=PHRASE_NULL;msgopts++)
			if (!msgopts->airesult || msgopts->airesult==&DoNothing)
				return msgopts->optionmsg;
		return	PHRASE_NULL;
	}

	return PHRASE_NULL;

}

AirStrucPtr	AirStruc::AcIsPlayer()
{
	if (this==NULL)	return this;
	if (this==Persons2::PlayerGhostAC)	return this;
	if (this==Persons2::PlayerSeenAC)	return this;
	return NULL;
}


AirStrucPtr	AirStruc::InPlayersElement()
{
	AirStrucPtr lead = this;
	while(lead->leader)
		lead = lead->Leader();

	for(AirStrucPtr ac = lead; ac; ac = ac->Follower())
		if(ac->AcIsPlayer())				
			return(ac);

	return(NULL);
}


AirStrucPtr		AirStruc::FindBuddy()
{
	if (!this)	
		return this;
	if (leader)
		return Leader();
	if (follower)
		return	Follower();
	if (fly.nextflight)
		return fly.nextflight;
	if (fly.leadflight)
		return fly.leadflight;
	return NULL;
}


AirStrucPtr		AirStruc::PlayerInFlight()
{
	AirStrucPtr	rv;
	rv=InPlayersElement();
	if (rv)
		return	rv;
	switch (position())
	{
	case 0:
		if (fly.nextflight)
			rv=fly.nextflight->InPlayersElement();
		break;
	case 1:
		if (leader && !follower && Leader()->fly.nextflight)
			rv=Leader()->fly.nextflight->InPlayersElement();
		break;
	case 2:
		if (!leader)		
			rv=(fly.leadelt()->InPlayersElement());
		break;
	case 3:
		if (leader && leader->follower==this)
		rv=(Leader()->fly.leadelt()->InPlayersElement());
	}
	return rv;
}


AirStrucPtr AirStruc::PlayerInGroup()
{
	for(AirStrucPtr lead = FindFormpos0(); lead; lead = lead->fly.nextflight)
		for(AirStrucPtr ac = lead; ac; ac = ac->Follower())
			if((ac == Persons2::PlayerGhostAC) || (ac == Persons2::PlayerSeenAC))
				return(ac);
	return(NULL);
}
	
AirStrucPtr		AirStruc::FindAirEscortLeader()
{
	INT3;
	return(NULL);

}


AirStrucPtr		AirStruc::AcCloseAttackingOneOfGroup(bool& unffound)
{
	SLong range = COMBATRANGE;
	AirStruc*	possiblevictim = NULL;
	AirStruc*	victim = NULL;
	AirStruc*	lead = FindGroupLeader();
	AirStruc*	eye;
	while (lead)
	{
		eye = lead;
		while (eye)
		{
			if (eye->ai.attacker)	
			{
				Art_Int.InterceptRangeFromTo(eye, eye->ai.attacker);
				if (		(Range < COMBATRANGE)	
						&&	(Range < range)
					)
				{
					 unffound = true;
					 possiblevictim = eye;
					if (		(eye != this)
							&&	(Art_Int.TargetFacingCaller(eye, eye->ai.attacker, ANGLES_40Deg))
							&&	(Art_Int.TargetOnCallerTail(eye, eye->ai.attacker, ANGLES_40Deg))
							&&	(Art_Int.AircraftAreClose(eye, this))
						)
					{
						 victim = eye;
	 					 range = Range;
					}
				}
			}
			eye=(AirStruc*)eye->follower;
		}
		lead=lead->fly.nextflight;
	}
	if (unffound)
	{
		if (victim)
			possiblevictim = victim;
	}


	return possiblevictim;
}


AirStrucPtr		AirStruc::RemoveElement()
{

	AirStruc*	leadf;
	if (fly.leadflight)
		leadf = fly.leadflight;
	else
		leadf = NULL;

	AirStruc*	nextf = this->fly.nextflight;

	AirStruc*	prevf = leadf;

	if (prevf)
	while (prevf->fly.nextflight!=this)
		prevf=prevf->fly.nextflight;


	
	if (prevf)
		prevf->fly.nextflight = nextf;

	if ((nextf)	&&	(position() == 0))
		if (nextf->position())
			nextf->formpos = formpos;
		else if (formpos == 0)
		{
			nextf->formpos = formpos;

			for (AirStruc* nf= nextf;nf;nf= nf->fly.nextflight)
				for (AirStruc* wing= nf;wing;wing= wing->Follower())
				{
					wing->fly.leadflight = nextf;

				}
			nextf->fly.leadflight = leadf;

		}

	fly.leadflight = NULL;
	fly.nextflight = NULL;

	formpos = FormationIndexMIN;
		

	return NULL;
}


AirStrucPtr		AirStruc::FindABuddyWithPlayerGivenPriority()
{
	AirStruc*	callee = FindBuddy();
	if	(		(PlayerInGroup())
			&&	(!AcIsPlayer())
		)			
			callee  = Manual_Pilot.ControlledAC2;

	return callee;
}


AirStrucPtr		AirStruc::FindABuddyNotPlayer()
{
		if (!this)	
		return this;
	if (leader)
		if (!Leader()->AcIsPlayer())
			return Leader();
	if (follower)
		if (!Follower()->AcIsPlayer())
		return	Follower();
	if (fly.nextflight)
		if (!fly.nextflight->AcIsPlayer())
		return fly.nextflight;
	if (fly.leadflight)
		if (!fly.leadflight->AcIsPlayer())
		return fly.leadflight;
	return NULL;

}


AirStrucPtr		AirStruc::FindAcInGroup()
{
	AirStruc*	buddy = FindBuddy();
	if (!buddy)
	{
		if (leader)
		{
			if (((AirStruc*) leader)->fly.nextflight)
				buddy = ((AirStruc*) leader)->fly.nextflight;
			else if (((AirStruc*) leader)->fly.leadflight)
				buddy = ((AirStruc*) leader)->fly.leadflight;
		}
	}
	return (buddy);
}

AirStrucPtr AirStruc::FindBandit(int& count)
{
	FP range2 = FP(VISIBLERANGE) * FP(VISIBLERANGE);
	int nearesti = -1;
	count = 0;
	for(int i = 0; i < Art_Int.ACARRAYSIZE; i++)
		if((Art_Int.ACArray[i]) && (Art_Int.ACArray[i]->nationality != nationality) && (!Art_Int.ACArray[i]->Status.deadtime))
		{
			AirStrucPtr ac = Art_Int.ACArray[i];
			FP acrange2 = Distance3DSquared(&ac->World);
			if(acrange2 < FP(VISIBLERANGE) * FP(VISIBLERANGE))
			{
				count++; 
				if(acrange2 < range2)
				{
					nearesti = i;
					range2 = acrange2;
				}
			}
		}
		
	if(nearesti == -1)
		return(NULL);
	else
	{
		Range = FSqrt(range2);
		return(Art_Int.ACArray[nearesti]->GetLeadAc());
	}
	
}

AirStrucPtr		AirStruc::FindAnyBandit(SLong& range, int& count)
{
	INT3;
	return(NULL);

	return NULL;
}


AirStrucPtr AirStruc::FindBanditOnTail()
{
	for(AirStrucPtr ac = AirStrucPtr(mobileitem::ACList); ac; ac = AirStrucPtr(ac->nextmobile))
		if((ac->nationality != nationality) && (ac->movecode == AUTO_COMBAT))
			if(Distance3DSquared(&ac->World) < FP(ENGAGERANGE) * FP(ENGAGERANGE))
			{
				FP dotprod = FP(World.X - ac->World.X) * FP(vel_x) + FP(World.Y - ac->World.Y) * FP(vel_y) + FP(World.Z - ac->World.Z) * FP(vel_z);
				dotprod /= (FP(vel_) * FP(Distance3D(&ac->World)));
				if(dotprod > 0.7)
					return(ac);
			}

	return(NULL);

}


bool AirStruc::InSameWave(AirStruc* trg)
{
	AirStruc* caller = FindGroupLeader();
	trg = trg->FindGroupLeader();
	if	(	(		(trg)
				&&	(trg->fly.leadflight == caller)
			)
			||
			(		(caller)
				&&	(caller->fly.leadflight == trg)
			)
		)
		return (true);
	else
		return (false);
}


void	ArtInt::AllChangeMovecode(AirStrucPtr leadac, AirStrucPtr trg, AutoMoveCodeTypeSelect movecode)
{
	AirStrucPtr	w=leadac;
	while(w)
	{
		AirStrucPtr	f=w;
		while (f)
		{
			f->SetUnfriendly(trg);
			f->movecode = movecode;
			f=*f->follower;
		}
		w=w->fly.nextflight;
	}
}

AirStrucPtr ArtInt::SplitUnit(AirStrucPtr ac, UnitSize& unitsize)
{		 
	AirStrucPtr ac2ic = NULL;
	if(ac->nationality == NAT_RAF)
	{
		if((!ac->follower) || (ac->Follower()->ai.manoeuvre == MANOEUVRE_FORCETOPCOVER))
		{
			unitsize = UNIT_RAF_SINGLE;
			ac2ic = NULL;
		}
		else if((!ac->fly.nextflight) || (ac->fly.nextflight->ai.manoeuvre == MANOEUVRE_FORCETOPCOVER))
		{
			unitsize = UNIT_RAF_SECTION;
			ac2ic = ac->Follower();
		}
		else if((!ac->fly.nextflight->fly.nextflight) || (ac->fly.nextflight->fly.nextflight->ai.manoeuvre == MANOEUVRE_FORCETOPCOVER))
		{
			unitsize = UNIT_RAF_FLIGHT;
			ac2ic = ac->fly.nextflight;
		}
		else if((!FindEscort(ac)) || (FindEscort(ac)->ai.manoeuvre == MANOEUVRE_FORCETOPCOVER))
		{
			unitsize = UNIT_RAF_SQUADRON;
			ac2ic = ac->fly.nextflight->fly.nextflight;
		}
		else
		{
			unitsize = UNIT_RAF_WING;
			ac2ic = FindEscort(ac);
		}
	}
	else if(ac->nationality == NAT_LUF)
	{
		if((!ac->follower) || (ac->Follower()->ai.manoeuvre == MANOEUVRE_FORCETOPCOVER))
		{
			unitsize = UNIT_LUF_SINGLE;
			ac2ic = NULL;
		}
		else if((!ac->fly.nextflight) || (ac->fly.nextflight->ai.manoeuvre == MANOEUVRE_FORCETOPCOVER))
		{
			unitsize = UNIT_LUF_ROTTE;
			ac2ic = ac->Follower();
		}
		else if((!ac->fly.nextflight->fly.nextflight) || (ac->fly.nextflight->fly.nextflight->ai.manoeuvre == MANOEUVRE_FORCETOPCOVER))
		{
			unitsize = UNIT_LUF_SCHWARME;
			ac2ic = ac->fly.nextflight;
		}
		else if((!ac->fly.nextflight->fly.nextflight->fly.nextflight) || (ac->fly.nextflight->fly.nextflight->fly.nextflight->ai.manoeuvre == MANOEUVRE_FORCETOPCOVER))
		{
			unitsize = UNIT_LUF_SCHWARME;
			ac2ic = ac->fly.nextflight->fly.nextflight;
		}
		else if((!ac->fly.nextflight->fly.nextflight->fly.nextflight->fly.nextflight) || (ac->fly.nextflight->fly.nextflight->fly.nextflight->fly.nextflight->ai.manoeuvre == MANOEUVRE_FORCETOPCOVER))
		{
			unitsize = UNIT_LUF_SCHWARME;
			ac2ic = ac->fly.nextflight->fly.nextflight->fly.nextflight;
		}
		else if((!FindEscort(ac)) || (FindEscort(ac)->ai.manoeuvre == MANOEUVRE_FORCETOPCOVER))
		{
			unitsize = UNIT_LUF_STAFFEL;
			ac2ic = ac->fly.nextflight->fly.nextflight->fly.nextflight->fly.nextflight;
		}
		else if((!0))
		{
			unitsize = UNIT_LUF_GRUPPEN;
			ac2ic = FindEscort(ac);
		}
	}
	else
		unitsize = UNIT_VOID;

	return(ac2ic);
}

AirStrucPtr AirStruc::GetLeadAc()
{
	if(fly.numinsag)
		if(fly.expandedsag)
			return(fly.expandedsag);
		else
			return(this);
	else
		if(formpos)
			return(FindFormpos0());
		else
			return(this);
}

bool AirStruc::IsUnexpandedSAG()
{
	if((fly.numinsag) && (!fly.expandedsag))
		return(true);
	else
		return(false);
}

AirStrucPtr ArtInt::FindTailie(AirStrucPtr ac)	
{
	AirStrucPtr tail = ac->FindFormpos0();
	while(tail->fly.nextflight)	tail = tail->fly.nextflight;
	while(tail->follower)		tail = tail->Follower();

	return(tail);
}

bool ArtInt::CanAttackType(AirStrucPtr ac, AirStrucPtr trg)	
{
	return(true);

}

bool AirStruc::IsOutNumberedBy(FP factor)
{
	AirStrucPtr pos0 = FindFormpos0();

	int num_us = Art_Int.CountSquadronSize(this);
	int numattackers = 0;

	for(AirStrucPtr ac = AirStrucPtr(ACList); ac; ac = AirStrucPtr(ac->nextmobile))
		if((ac->nationality != nationality) && ((ac->movecode == AUTO_COMBAT) || (ac->movecode == AUTO_PRECOMBAT)))
			if((ac->ai.unfriendly) && (ac->ai.unfriendly->Status.size == AIRSTRUCSIZE))
				if(AirStrucPtr(ac->ai.unfriendly)->FindFormpos0() == pos0)
					numattackers++;

	if((!pos0->fly.numinsag) && (pos0->fly.expandedsag))
		pos0 = pos0->fly.expandedsag;

	for(AirStrucPtr sag = AirStrucPtr(SAGList); sag; sag = AirStrucPtr(sag->nextmobile))
		if((sag->nationality != nationality) && ((sag->movecode == AUTOSAG_COMBAT) || (sag->movecode == AUTOSAG_PRECOMBAT)))
			if((sag->ai.unfriendly) && (sag->ai.unfriendly->Status.size == AIRSTRUCSIZE))
				if(AirStrucPtr(sag->ai.unfriendly) == pos0)
					numattackers += Art_Int.CountSquadronSize(sag);

	if(FP(numattackers) >= FP(num_us) * factor)
		return(true);
	else
		return(false);
}

void AirStruc::SetUnfriendly(AirStrucPtr newtrg)
{
	if((newtrg) && ((newtrg->Status.deadtime && !newtrg->uniqueID.commsmove) || (newtrg->movecode == AUTO_NOPPILOT) || (newtrg->movecode == AUTOSAG_DESTROYED)))
		INT3;

	DoAllSAGChecks();

	if((ai.unfriendly) && (ai.unfriendly->Status.size == AIRSTRUCSIZE) && (AirStrucPtr(ai.unfriendly)->ai.attacker == this))
		AirStrucPtr(ai.unfriendly)->ai.attacker = NULL;

	ai.unfriendly = newtrg;

	if((newtrg) && (newtrg->Status.size == AIRSTRUCSIZE) && (newtrg->ai.attacker == NULL))
		if((newtrg->fly.numinsag) && (!fly.numinsag) && (fly.expandedsag))
			fly.expandedsag->SetUnfriendly(newtrg);
		else
			newtrg->ai.attacker = this;

	DoAllSAGChecks();
}

Bool AirStruc::ShouldGoHome()
{
	{
		if((nationality == NAT_RAF) && (World.X - World.Z > METRES80KM))
			return(TRUE);
	}

	{
		if(FuelShort(10 * 60 * 100))
			return(TRUE);
	}

	if((!fly.numinsag) && (classtype->visible != DEF))
	{
		int totalammo = 0;
		for(UWord index = 0; index < 6; index++)	
		{
			SLong xpos, ypos, zpos;	ULong mvel;							
			UWord mdelay, mburst;;										
			WeapAnimData* weapon = SHAPE.GetWeaponLauncher(this, index, xpos, ypos, zpos, mvel, mdelay, mburst, LT_BULLET);
			if((weapon)	&& (weapon->LoadedStores > 0))
				totalammo += weapon->LoadedStores;						
		}											
		if(totalammo <= 0)
			return(TRUE);
	}

	if(AircraftDamaged())
		return(TRUE);

	return(FALSE);
}

Bool AirStruc::GroupShouldGoHome(FP fract)
{
	int numgohome = 0;
	int numinsquad = 0;
	for(AirStrucPtr ld = FindFormpos0(); ld; ld = ld->fly.nextflight)
		for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
			if(ac != Persons2::PlayerGhostAC)
			{
				numinsquad++;
				if(ac->ShouldGoHome())
					numgohome++;
			}

	if(FP(numgohome) >= fract * FP(numinsquad))
		return(TRUE);
	else
		return(FALSE);
}



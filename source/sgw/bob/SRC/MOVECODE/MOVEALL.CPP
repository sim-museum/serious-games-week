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

#include <time.h>
#include <math.h>
#include <string.h>
#include	"DOSDEFS.H"
	#define F_COMMON
	#define F_GRAFIX
	#define F_BATTLE
#include	"FILES.G"  
#include	"WORLD.H"
#include	"WORLDINC.H"
#include	"FLYMODEL.H"
#include	"TRANSITE.H"
#include	"FILES.G"
#include	"PERSONS2.H"
#include	"AI.H"
#include	"RANGES.H"
#include	"MYMATH.H"
#include	"MILES.H"
#include	"WINMOVE.H"
#include	"REPLAY.H"
#include	"FILES.G"
#include	"WORLDINC.H"
#include	"PLANETYP.H"
#include	"MYANGLES.H"
#include	"ENUMBITS.M"
#include	"MYTIME.H"
#if BOB_LINUX
#include	"KEYTEST.H"
#endif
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
#include	"RANGES.H"
#include	"MODVEC.H"
#include	"MODEL.H"
#include	"SHAPES.H"
#define	 sagmove_REQUIRED	SAGAirstruc:AirStruc
#include "SAGMOVE.H"

#include	"MONOTXT.H"
#if defined(BOB_LINUX)
void bob_ai_vis_tick(AirStrucPtr eye);
#endif

MobileItemPtr	mobileitem::SAGList=NULL;
MobileItemPtr	mobileitem::ACList=NULL;
MobileItemPtr	mobileitem::MobileList=NULL;
TransientItemPtr	TransientItem::TransientList=NULL;
WorldStuff*		mobileitem::currworld=NULL;
UByte	mobileitem::timerseed=0;
int		mobileitem::timeofday=0;


#ifndef	NDEBUG
#endif

static	bool	checkMemNow = false;

#ifdef	_FRAMECOUNT_
static	int	frameCount = 0;

#define AFX_CDECL __cdecl
typedef char CHAR;
#define CONST               const
typedef CONST CHAR *LPCSTR, *PCSTR;
typedef LPCSTR LPCTSTR;
void AFX_CDECL AfxTrace(LPCTSTR lpszFormat, ...);

#endif
int bdg_sight_zone(AirStrucPtr ac, AirStrucPtr o);
static bool bdg_a7_zone2();
static bool bdg_sub_on() { static int o = -1; if (o < 0) o = (getenv("BOB_PILOT_SUBSKILL") && !strcmp(getenv("BOB_PILOT_SUBSKILL"), "0")) ? 0 : 1; return o != 0; }
struct BdgSub { unsigned key; signed char d[4]; };
static BdgSub s_bdg_sub[4096];
static int bdg_cl255(int v) { return v < 0 ? 0 : v > 255 ? 255 : v; }
static BdgSub* bdg_sub(AirStrucPtr me)
{
	const unsigned id = unsigned(me->uniqueID.count), key = id + 1;
	unsigned h = (id * 2654435761u) >> 20;
	for (int k = 0; k < 4096; k++, h = (h + 1) & 4095)
	{	BdgSub& s = s_bdg_sub[h];
		if (s.key == key) return &s;
		if (s.key) continue;
		s.key = key; s.d[0] = s.d[1] = s.d[2] = s.d[3] = 0;
		AirStrucPtr r = me;
		for (int j = 0; j < 8; j++)
		{	AirStrucPtr n = r->Leader(); if (!n && r->formpos) n = r->fly.leadflight;
			if (!n || n == r || n->Status.size != AIRSTRUCSIZE) break; r = n; }
		const unsigned sq = unsigned(r->uniqueID.count);
		const int base = int(me->ai.combatskill);
		if (bdg_sub_on())
		{	unsigned x = id * 2654435761u ^ sq * 40503u ^ unsigned(int(me->nationality) + 1) * 0x9E3779B1u ^ 0x5EED5EEDu; if (!x) x = 1;
			const int sp = base >= int(SKILL_ACE) ? 1 : base < int(SKILL_VETERAN) ? 2 : 1;
			int d[4]; for (int j = 0; j < 4; j++) { x ^= x << 13; x ^= x >> 17; x ^= x << 5; d[j] = int(x % (2u * sp + 1u)) - sp; }
			const bool low = base < int(SKILL_VETERAN), lead = (me->Leader() == 0 && me->formpos == 0);
			d[0] += (low ? -1 : 0) + (lead ? 1 : 0);
			d[2] += (low ? -1 : 0);
			d[3] += (lead ? 1 : 0);
			for (int j = 0; j < 4; j++) s.d[j] = (signed char)d[j];
		}
		static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_SUBSKILL") ? 1 : 0;
		if (tr) { fprintf(stderr, "[subskill] id=%u nat=%d sq=%u base=%d eyes %d flying %d gunnery %d nerve %d%s\n", id, int(me->nationality), sq, base,
				bdg_cl255(base + 15 * s.d[0]), bdg_cl255(base + 15 * s.d[1]), bdg_cl255(base + 15 * s.d[2]), bdg_cl255(base + 15 * s.d[3]), bdg_sub_on() ? "" : " (subskill off)"); fflush(stderr); }
		return &s;
	}
	return 0;
}
static int bdg_sub_val(AirStrucPtr me, int i) { BdgSub* s = bdg_sub(me); return bdg_cl255(int(me->ai.combatskill) + (s ? 15 * s->d[i] : 0)); }
int bdg_eyes(AirStrucPtr me)    { return bdg_sub_val(me, 0); }
int bdg_flying(AirStrucPtr me)  { return bdg_sub_val(me, 1); }
int bdg_gunnery(AirStrucPtr me) { return bdg_sub_val(me, 2); }
int bdg_nerve(AirStrucPtr me)   { return bdg_sub_val(me, 3); }
float bdg_gun_lead(AirStrucPtr me)
{	BdgSub* s = bdg_sub(me); if (!s || s->d[2] >= 0) return 1.0f;
	const float f = 1.0f + 0.12f * float(s->d[2]); return f < 0.5f ? 0.5f : f; }

static bool bdg_thr_on() { static int o = -1; if (o < 0) o = (getenv("BOB_THREAT") && !strcmp(getenv("BOB_THREAT"), "1")) ? 1 : 0; return o != 0; }
struct BdgThr { unsigned key, uid; float lv; long seen, gate, clear, trip; };
static BdgThr s_bdg_thr[2048];
static long bdg_thr_t = 0;
static float bdg_react(AirStrucPtr me) { return 0.6f + 0.04f * float(bdg_nerve(me)) / 15.0f; }
static BdgThr* bdg_thr(AirStrucPtr me, bool create)
{
	const unsigned key = unsigned(me->uniqueID.count) + 1; unsigned h = (key * 2654435761u) >> 21;
	for (int k = 0; k < 2048; k++, h = (h + 1) & 2047)
	{	BdgThr& s = s_bdg_thr[h];
		if (s.key == key) return &s;
		if (!s.key) { if (!create) return 0; s = BdgThr(); s.key = key; s.gate = s.clear = s.trip = -1; s.seen = -100000; return &s; } }
	return 0;
}
static void bdg_threat_step(MobileItemPtr list)
{
	static long tt = 0, tnext = 25; static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_THREAT") ? 1 : 0;
	bdg_thr_t += Timer_Code.FRAMETIME;
	if ((tt += Timer_Code.FRAMETIME) < tnext) return;
	tnext += 25;
	const float dt = 0.25f;
	for (AirStrucPtr ac = AirStrucPtr(list); ac; ac = AirStrucPtr(ac->nextmobile))
	{
		if (ac->Status.deaded || ac == Persons2::PlayerSeenAC || ac == Persons2::PlayerGhostAC) continue;
		const int vis = int(ac->classtype->visible);
		if (vis != SPIT && vis != HURR && vis != ME109) continue;
		bdg_sub(ac);
		if (!bdg_thr_on()) continue;
		BdgThr* e = bdg_thr(ac, true); if (!e) continue;
		AirStrucPtr u = (ac->movecode == AUTO_COMBAT && ac->ai.unfriendly && ac->ai.unfriendly->Status.size == AIRSTRUCSIZE) ? AirStrucPtr(ac->ai.unfriendly) : 0;
		if (!u || u->nationality == ac->nationality) { e->lv -= 0.5f * e->lv * dt; e->uid = 0; e->gate = e->clear = e->trip = -1; continue; }
		if (e->uid != unsigned(u->uniqueID.count)) { e->uid = u->uniqueID.count; e->lv = 0; e->seen = -100000; e->gate = e->clear = e->trip = -1; }
		const float dx = float(u->World.X - ac->World.X) * 0.01f, dy = float(u->World.Y - ac->World.Y) * 0.01f, dz = float(u->World.Z - ac->World.Z) * 0.01f;
		const float r = sqrtf(dx * dx + dy * dy + dz * dz) + 0.01f;
		const int z = bdg_sight_zone(ac, u);
		if (z == 0 || (z == 1 && r < 300.0f)) e->seen = bdg_thr_t;
		const long mem = 400 + 600L * bdg_eyes(ac) / 255;
		const bool know = bdg_thr_t - e->seen <= mem;
		const float mvx = float(ac->vel_x), mvy = float(ac->vel_y), mvz = float(ac->vel_z), uvx = float(u->vel_x), uvy = float(u->vel_y), uvz = float(u->vel_z);
		const float mv = sqrtf(mvx * mvx + mvy * mvy + mvz * mvz) + 1.0f, uv = sqrtf(uvx * uvx + uvy * uvy + uvz * uvz) + 1.0f;
		const float cu = -(uvx * dx + uvy * dy + uvz * dz) / (uv * r);
		const float cm = (mvx * dx + mvy * dy + mvz * dz) / (mv * r);
		float in = 0.0f;
		if (know)
		{	const float aon = acosf(cu > 1.0f ? 1.0f : cu < -1.0f ? -1.0f : cu) * 57.2958f;
			const float fa = aon < 60.0f ? 1.0f - aon / 60.0f : 0.0f, fr = r < 600.0f ? 1.0f : r < 3000.0f ? (3000.0f - r) / 2400.0f : 0.0f;
			const float fb = cm < 0.0f ? 1.0f : 0.3f;
			const float G2 = 2.0f * 9.80665f * 1e6f;
			float de = ((float(u->World.Y) * 0.01f + uv * uv / G2) - (float(ac->World.Y) * 0.01f + mv * mv / G2)) / 1000.0f; if (de > 0.5f) de = 0.5f; if (de < -0.5f) de = -0.5f;
			in = fa * fr * fb * (1.0f + de); }
		e->lv += (in - 0.5f * e->lv) * dt; if (e->lv < 0.0f) e->lv = 0.0f;
		const float react = bdg_react(ac);
		const bool og = r < 500.0f && (cm * mv <= cu * uv) && (cm * cm + cu * cu > 1.0f);
		if (og) { if (e->gate < 0) e->gate = bdg_thr_t; e->clear = -1; }
		else if (e->gate >= 0 && e->trip < 0) { if (e->clear < 0) e->clear = bdg_thr_t; else if (bdg_thr_t - e->clear > 300) { if (tr) fprintf(stderr, "[threat] t=%.2f id=%d eyes=%d nerve=%d react=%.2f gate held, integrator never tripped (level %.2f)\n", bdg_thr_t * 0.01, int(ac->uniqueID.count), bdg_eyes(ac), bdg_nerve(ac), react, e->lv); e->gate = e->clear = -1; } }
		if (e->lv >= react && e->trip < 0)
		{	e->trip = bdg_thr_t;
			if (tr) fprintf(stderr, "[threat] t=%.2f id=%d vs %d eyes=%d nerve=%d react=%.2f level=%.2f trip, delay after the old gate %s%.2f s\n", bdg_thr_t * 0.01, int(ac->uniqueID.count), int(u->uniqueID.count),
				bdg_eyes(ac), bdg_nerve(ac), react, e->lv, e->gate >= 0 ? "" : "(gate not held) ", e->gate >= 0 ? (bdg_thr_t - e->gate) * 0.01 : 0.0); }
		if (e->lv < 0.5f * react && e->trip >= 0) e->trip = e->gate = e->clear = -1;
	}
}
bool bdg_threat_allows(AirStrucPtr me, AirStrucPtr unf)
{
	static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_THREAT") ? 1 : 0;
	static long n_old = 0, n_new = 0;
	bool ok = true;
	if (bdg_thr_on())
	{	BdgThr* e = bdg_thr(me, false);
		if (e && e->uid == unsigned(unf->uniqueID.count)) ok = e->lv >= bdg_react(me); }
	n_old++; if (ok) n_new++;
	if (tr) fprintf(stderr, "[threat] t=%.2f decide id=%d vs %d old gate holds -> %s (old %ld, threatened %ld)\n", bdg_thr_t * 0.01, int(me->uniqueID.count), int(unf->uniqueID.count), ok ? "THREATENED" : "not threatened", n_old, n_new);
	return ok;
}

int bdg_sight_zone(AirStrucPtr ac, AirStrucPtr o)
{
	const float K = 6.2831853f / 65536.0f;
	const float h = float(UWord(ac->hdg)) * K, pt = float(SWord(ac->pitch)) * K, rl = float(SWord(ac->roll)) * K;
	const float fx = sinf(h) * cosf(pt), fy = sinf(pt), fz = cosf(h) * cosf(pt);
	const float rx = cosf(h), ry = 0, rz = -sinf(h);
	const float ux = -sinf(h) * sinf(pt), uy = cosf(pt), uz = -cosf(h) * sinf(pt);
	const float R1x = rx * cosf(rl) - ux * sinf(rl), R1y = ry * cosf(rl) - uy * sinf(rl), R1z = rz * cosf(rl) - uz * sinf(rl);
	const float U1x = ux * cosf(rl) + rx * sinf(rl), U1y = uy * cosf(rl) + ry * sinf(rl), U1z = uz * cosf(rl) + rz * sinf(rl);
	const float dx = float(o->World.X - ac->World.X), dy = float(o->World.Y - ac->World.Y), dz = float(o->World.Z - ac->World.Z);
	const float d = sqrtf(dx * dx + dy * dy + dz * dz); if (d < 1) return 0;
	if (d > 400000.0f) return 5;
	const COORDS3D& sun = mobileitem::currworld->sunpos;
	const float sx = float(sun.X - ac->World.X), sy = float(sun.Y - ac->World.Y), sz = float(sun.Z - ac->World.Z);
	const float sd = sqrtf(sx * sx + sy * sy + sz * sz);
	if (sd > 1 && (dx * sx + dy * sy + dz * sz) / (d * sd) > 0.985f) return 4;
	const float bx = (dx * fx + dy * fy + dz * fz), by = (dx * R1x + dy * R1y + dz * R1z), bz = (dx * U1x + dy * U1y + dz * U1z);
	const float az = atan2f(by, bx) * 57.3f, el = atan2f(bz, sqrtf(bx * bx + by * by)) * 57.3f;
	if (el < -20.0f) return 2;
	if (fabsf(az) < 20.0f && el < -5.0f) return 1;
	if (fabsf(az) > 155.0f && el < 15.0f) return 3;
	return 0;
}

bool bdg_ext_keeps_lost(AirStrucPtr ac, AirStrucPtr u);
static void bdg_sight_loss(MobileItemPtr list)
{
	static int on = -1, tr = 0; if (on < 0) { on = getenv("BOB_NO_SIGHT_LOSS") ? 0 : 1; tr = getenv("BOB_TRACE_SIGHT") ? 1 : 0; }
	static long t = 0, tnext = 25, nlost = 0;
	if (!on || (t += Timer_Code.FRAMETIME) < tnext) return;
	tnext += 25;
	enum { NS = 1024 };
	static struct { unsigned id, uid; long unseen; } s[NS];
	static struct { unsigned id; long t; } s_lost[NS];
	if (tr) for (AirStrucPtr ac = AirStrucPtr(list); ac; ac = AirStrucPtr(ac->nextmobile)) {
		auto& g = s_lost[(unsigned(ac->uniqueID.count) * 2654435761u >> 8) & (NS - 1)];
		if (g.id == unsigned(ac->uniqueID.count) && g.t && ac->movecode == AUTO_COMBAT) {
			fprintf(stderr, "[sightregain] id=%d back in combat after %.1fs\n", int(ac->uniqueID.count), (t - g.t) / 100.0); g.t = 0; } }
	for (AirStrucPtr ac = AirStrucPtr(list); ac; ac = AirStrucPtr(ac->nextmobile))
	{
		if (ac->movecode != AUTO_COMBAT || ac->Status.deaded || ac == Persons2::PlayerSeenAC || ac == Persons2::PlayerGhostAC) continue;
		const int vis = int(ac->classtype->visible);
		if (vis != SPIT && vis != HURR && vis != ME109) continue;
		if (!ac->ai.unfriendly || ac->ai.unfriendly->Status.size != AIRSTRUCSIZE) continue;
		AirStrucPtr u = AirStrucPtr(ac->ai.unfriendly);
		auto& e = s[(unsigned(ac->uniqueID.count) * 2654435761u >> 8) & (NS - 1)];
		if (e.id != unsigned(ac->uniqueID.count) || e.uid != unsigned(u->uniqueID.count)) { e.id = ac->uniqueID.count; e.uid = u->uniqueID.count; e.unseen = 0; }
		const int z = bdg_sight_zone(ac, u);
		if (z == 0 || (z == 1 && ac->Distance3DSquared(&u->World) < 30000.0 * 30000.0)) { e.unseen = 0; continue; }
		e.unseen += 25;
		long limit = 300 + long(bdg_eyes(ac)) * 5;
		if (u->classtype->aerobaticfactor == AEROBATIC_LOW) limit *= 2;
		if (e.unseen < limit) continue;
		if ((z == 3 || (z == 2 && bdg_a7_zone2())) && bdg_ext_keeps_lost(ac, u)) { e.unseen = 0; continue; }
		nlost++;
		if (tr) fprintf(stderr, "[sightlost] t=%lds id=%d skill=%d target=%d zone=%d unseen=%.1fs range=%.0f m man=%d total=%ld\n", t / 100,
			int(ac->uniqueID.count), int(ac->ai.combatskill), int(u->uniqueID.count), z, e.unseen / 100.0,
			sqrt(ac->Distance3DSquared(&u->World)) / 100.0, int(ac->ai.manoeuvre), nlost);
		e.unseen = 0;
		Art_Int.BreakOff(ac);
		if (tr) { auto& g = s_lost[(unsigned(ac->uniqueID.count) * 2654435761u >> 8) & (NS - 1)]; g.id = ac->uniqueID.count; g.t = t; }
	}
}

#if defined(BOB_LINUX)
#include <pthread.h>
int bdg_rnd_who = 0;
thread_local int bdg_in_sim = 0;
volatile int bdg_sim_started = 0;
volatile int bdg_in_moveall = 0;
volatile unsigned long bdg_sim_tid = 0;
#include <unistd.h>
#include <sys/syscall.h>
#include <execinfo.h>
void bdg_rnd_hook(void* ra) {
	fprintf(stderr, "[rndw] %p tid=%ld n=%u\n", ra, (long)syscall(SYS_gettid), (unsigned)Math_Lib.GetRndCount());
	static int bt = -1; if (bt < 0) { const char* e = getenv("BOB_TRACE_RND"); bt = (e && e[0]=='3') ? 1 : 0; }
	if (bt) { void* fr[14]; int k = backtrace(fr, 14); fprintf(stderr, "[rndbt]"); for (int i = 2; i < k; i++) fprintf(stderr, " %p", fr[i]); fprintf(stderr, "\n"); }
}
#endif
#if defined(BOB_LINUX)
void bdg_bt_line(const char* tag) { void* fr[16]; int k = backtrace(fr, 16); fprintf(stderr, "%s bt", tag); for (int i = 1; i < k; i++) fprintf(stderr, " %p", fr[i]); fprintf(stderr, "\n"); }
#endif
#if defined(BOB_LINUX)
extern "C" int bob_coarse_ground_cm(long x_cm, long z_cm);
#endif
void mobileitem::MoveAll(WorldStuff& world)
{
#if defined(BOB_LINUX)
	bdg_sim_tid = (unsigned long)pthread_self();
	bdg_in_moveall = 1;
#endif
	for(AirStrucPtr ac = AirStrucPtr(ACList); ac; ac = AirStrucPtr(ac->nextmobile))
		ac->ai.moved = FALSE;

#if defined(BOB_LINUX)
	static int bdg_trr = -1; if (bdg_trr < 0) bdg_trr = getenv("BOB_TRACE_RND") ? atoi(getenv("BOB_TRACE_RND")) : 0;
	static int bdg_rf = 0; unsigned bdg_rc0 = (unsigned)Math_Lib.GetRndCount();
	bdg_rnd_who = bdg_trr && bdg_rf < 100 && bdg_trr != 2;
#endif
#if defined(BOB_LINUX)
	{ extern void bob_coolant_tick_all(int, MobileItemPtr); bob_coolant_tick_all(int(Timer_Code.FRAMETIME), ACList); }
#endif
	MoveList(ACList, world);

#if defined(BOB_LINUX)
	bdg_in_moveall = 0;
	bdg_rnd_who = 0;
	if (bdg_trr && (bdg_rf < 100 || bdg_trr == 2)) fprintf(stderr, "[rnd] f=%d in=%u out=%u\n", bdg_rf++, bdg_rc0, (unsigned)Math_Lib.GetRndCount());
	{ extern long bdg_simtime_cs; bdg_simtime_cs += Timer_Code.FRAMETIME; }
	{ extern void bob_ctrldmg_tick_all(int, MobileItemPtr); bob_ctrldmg_tick_all(int(Timer_Code.FRAMETIME), ACList); }
	bdg_sight_loss(ACList);
	{ extern void bdg_a7_home_guard(MobileItemPtr); bdg_a7_home_guard(ACList); }
	{ extern void bob_fm_fbench_hold(MobileItemPtr); bob_fm_fbench_hold(ACList); }
	bdg_threat_step(ACList);
	{
		static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_SIGHT") ? 1 : 0;
		static long t = 0, tnext = 100, trep = 3000; static long cnt[2][6], rsame, ropp;
		if (tr && (t += Timer_Code.FRAMETIME) >= tnext)
		{
			tnext += 100;
			const float K = 6.2831853f / 65536.0f;
			const COORDS3D& sun = mobileitem::currworld->sunpos;
			for (AirStrucPtr ac = AirStrucPtr(ACList); ac; ac = AirStrucPtr(ac->nextmobile))
			{
				if (ac->movecode != AUTO_COMBAT || ac->Status.deaded) continue;
				const int vis = int(ac->classtype->visible);
				if (vis != SPIT && vis != HURR && vis != ME109) continue;
				{ const float rl = float(SWord(ac->roll)) * K;
				  if (ac->fly.pModel && fabsf(rl) > 0.5f && fabsf(rl) < 1.4f) { const float dh = float(ac->fly.dhdg);
					if (dh != 0) { if ((dh > 0) == (rl > 0)) rsame++; else ropp++; } } }
				auto zone = [&](AirStrucPtr o) -> int { return bdg_sight_zone(ac, o); };
				AirStrucPtr u = (ac->ai.unfriendly && ac->ai.unfriendly->Status.size == AIRSTRUCSIZE) ? AirStrucPtr(ac->ai.unfriendly) : NULL;
				if (u) cnt[0][zone(u)]++;
				for (AirStrucPtr e = AirStrucPtr(ACList); e; e = AirStrucPtr(e->nextmobile))
					if (e->nationality != ac->nationality && e->ai.unfriendly == ac && !e->Status.deaded
					    && ac->Distance3DSquared(&e->World) < 150000.0 * 150000.0)
						cnt[1][zone(e)]++;
			}
			if (t >= trep) { trep += 3000;
				for (int k = 0; k < 2; k++) { long n = 0; for (int z = 0; z < 6; z++) n += cnt[k][z];
					fprintf(stderr, "[sight] t=%lds %s n=%ld visible=%ld nose=%ld belly=%ld behind=%ld sun=%ld far=%ld\n", t / 100,
						k ? "threat" : "target", n, cnt[k][0], cnt[k][1], cnt[k][2], cnt[k][3], cnt[k][4], cnt[k][5]); }
				fprintf(stderr, "[sight] rollsign same=%ld opp=%ld (roll>0 with dhdg>0)\n", rsame, ropp); }
		}
	}
	extern long bdg_pursuit_count;
	{
		static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_CLONE") ? 1 : 0;
		if (tr)
		{
			enum { NS = 512, RH = 64 };
			struct CS { unsigned id; int run, head; float x[RH], y[RH], z[RH]; AirStrucPtr ac; unsigned frame; };
			static CS cs[NS]; static long t = 0, tnext = 100, tpair = 1000; static unsigned frame = 0;
			static unsigned lastrep[NS][NS / 32]; static long s_pairs, s_trail, s_side;
			t += Timer_Code.FRAMETIME;
			if (t >= tnext) {
				tnext += 100; frame++;
				for (AirStrucPtr ac = AirStrucPtr(ACList); ac; ac = AirStrucPtr(ac->nextmobile)) {
					CS& c = cs[(unsigned(ac->uniqueID.count) * 2654435761u >> 9) & (NS - 1)];
					if (c.id != unsigned(ac->uniqueID.count)) { c.id = ac->uniqueID.count; c.run = 0; c.head = 0; }
					if (ac->movecode != AUTO_COMBAT || ac->Status.deaded) { c.run = 0; continue; }
					c.head = (c.head + 1) % RH; c.x[c.head] = ac->World.X * 0.01f; c.y[c.head] = ac->World.Y * 0.01f; c.z[c.head] = ac->World.Z * 0.01f;
					c.run++; c.ac = ac; c.frame = frame;
				}
				if (t >= tpair) {
					tpair += 1000;
					{
						int nc = 0; for (int i = 0; i < NS; i++) if (cs[i].frame == frame && cs[i].run > 0) nc++;
						extern long bdg_pursuit_count;
						fprintf(stderr, "[clone] census t=%lds in_combat=%d pairs=%ld trail=%ld side=%ld per1000=%.1f pursuit_offsets=%ld\n", t / 100, nc,
						        s_pairs, s_trail, s_side, s_pairs ? 1000.0 * double(s_trail + s_side) / double(s_pairs) : 0.0, bdg_pursuit_count);
					}
					if ((tpair / 1000) % 3 == 0) memset(lastrep, 0, sizeof lastrep);
					for (int i = 0; i < NS; i++) {
						CS& A = cs[i]; if (A.run < 18 || A.frame != frame) continue;
						for (int j = i + 1; j < NS; j++) {
							CS& B = cs[j]; if (B.run < 18 || B.frame != frame || A.ac->nationality != B.ac->nationality) continue;
							if (lastrep[i][j >> 5] & (1u << (j & 31))) continue;
							s_pairs++;
							#define CPOS(C, k, v) C.v[((C.head - (k)) % RH + RH) % RH]
							float ox = 0, oy = 0, oz = 0;
							for (int k = 0; k < 10; k++) { ox += CPOS(B, k, x) - CPOS(A, k, x); oy += CPOS(B, k, y) - CPOS(A, k, y); oz += CPOS(B, k, z) - CPOS(A, k, z); }
							ox /= 10; oy /= 10; oz /= 10;
							float side = 0;
							for (int k = 0; k < 10; k++) { const float ex = CPOS(B, k, x) - CPOS(A, k, x) - ox, ey = CPOS(B, k, y) - CPOS(A, k, y) - oy, ez = CPOS(B, k, z) - CPOS(A, k, z) - oz; side += sqrtf(ex * ex + ey * ey + ez * ez); }
							side /= 10;
							const float sep = sqrtf(ox * ox + oy * oy + oz * oz);
							float best = 1e9f; int blag = 0;
							for (int lag = 1; lag <= 8; lag++) for (int dir = 0; dir < 2; dir++) {
								CS& P = dir ? A : B; CS& Q = dir ? B : A;
								if (Q.run < 10 + lag) continue;
								float e = 0;
								for (int k = 0; k < 10; k++) { const float ex = CPOS(P, k, x) - CPOS(Q, k + lag, x), ey = CPOS(P, k, y) - CPOS(Q, k + lag, y), ez = CPOS(P, k, z) - CPOS(Q, k + lag, z); e += sqrtf(ex * ex + ey * ey + ez * ez); }
								e /= 10; if (e < best) { best = e; blag = dir ? lag : -lag; }
							}
							#undef CPOS
							const bool trail = best < 50.0f && sep > 60.0f, sidec = side < 15.0f && sep > 60.0f;
							if (trail || sidec) {
								lastrep[i][j >> 5] |= 1u << (j & 31); if (trail) s_trail++; else s_side++;
								fprintf(stderr, "[clone] t=%lds %s a=%d shape=%d man=%d b=%d shape=%d man=%d sep=%.0f trail_err=%.0f lag=%d side_err=%.0f lead=%d skill=%d,%d unf=%d,%d urange=%.0f,%.0f\n", t / 100,
								        trail ? "TRAIL" : "SIDE", int(A.ac->uniqueID.count), int(A.ac->classtype->visible), int(A.ac->ai.manoeuvre),
								        int(B.ac->uniqueID.count), int(B.ac->classtype->visible), int(B.ac->ai.manoeuvre), sep, best, blag, side,
								        int(A.ac->Follower() == B.ac || B.ac->Follower() == A.ac), int(A.ac->ai.combatskill), int(B.ac->ai.combatskill),
								        A.ac->ai.unfriendly ? int(A.ac->ai.unfriendly->uniqueID.count) : -1, B.ac->ai.unfriendly ? int(B.ac->ai.unfriendly->uniqueID.count) : -1,
								        A.ac->ai.unfriendly ? sqrtf(float(A.ac->Distance3DSquared(&A.ac->ai.unfriendly->World))) * 0.01f : -1.0f,
								        B.ac->ai.unfriendly ? sqrtf(float(B.ac->Distance3DSquared(&B.ac->ai.unfriendly->World))) * 0.01f : -1.0f);
							}
						}
					}
				}
			}
		}
	}
#endif
#if defined(BOB_LINUX)
	{
		static int dbg = -1;
		if (dbg < 0) dbg = getenv("BOB_TRACE_ACCOUNT") ? 1 : 0;
		if (dbg)
		{
			static long frames = 0; static int maxseen = 0;
			int cnt = 0;
			for (AirStrucPtr a = AirStrucPtr(ACList); a && cnt < 256; a = AirStrucPtr(a->nextmobile)) cnt++;
			if (cnt > maxseen) maxseen = cnt;
			if ((frames % 600) == 0)
				fprintf(stderr, "[accnt] aircraft in this world: now=%d MAX=%d (frame sample %ld)\n",
				        cnt, maxseen, frames / 600), fflush(stderr);
			frames++;
		}
	}
#endif

	SAGAirstruc::MoveAllSAGs(world);

	MoveList(MobileList, world);
#if defined(BOB_LINUX)
	{
		static int sh_n = -1; static long sh_f = 0;
		if (sh_n < 0) { const char* e = getenv("BOB_STATE_HASH"); sh_n = e ? atoi(e) : 0; }
		++sh_f;
		if (sh_n > 0 && sh_f % sh_n == 0)
		{
			static const bool per = getenv("BOB_STATE_HASH_AC") != 0;
			struct H { unsigned long long h; H() : h(1469598103934665603ULL) {}
				void m(const void* p, int n) { const unsigned char* b = (const unsigned char*)p; for (int i = 0; i < n; i++) { h ^= b[i]; h *= 1099511628211ULL; } }
				void i(int v) { m(&v, 4); } };
			H ha, hf, hm; int nac = 0, nm = 0;
			for (MobileItemPtr e = ACList; e; e = e->nextmobile)
			{
				AirStrucPtr ac = (AirStrucPtr)e; H a, f; nac++;
				a.i(int(ac->uniqueID.count)); a.m(&ac->World, sizeof(ac->World)); a.i(int(ac->hdg)); a.i(int(ac->pitch)); a.i(int(ac->roll));
				a.i(int(ac->vel_)); a.i(int(ac->vel_x)); a.i(int(ac->vel_y)); a.i(int(ac->vel_z)); a.i(int(ac->movecode)); a.i(int(ac->ai.manoeuvre));
				a.i(ac->ai.unfriendly ? int(ac->ai.unfriendly->uniqueID.count) : -1);
				if (ac->fly.pModel) { const Model* pm = ac->fly.pModel; f.m(&pm->Pos, sizeof(pm->Pos)); f.m(&pm->Vel, sizeof(pm->Vel)); f.m(&pm->RotVel, sizeof(pm->RotVel)); f.m(&pm->Ori, sizeof(pm->Ori)); }
				ha.m(&a.h, 8); hf.m(&f.h, 8);
				if (per) fprintf(stderr, "[shac] f=%ld id=%d a=%016llx fdm=%016llx x=%ld y=%ld z=%ld mc=%d man=%d v=%d hdg=%d p=%d r=%d mt=%d ms=%d\n", sh_f, int(ac->uniqueID.count), a.h, f.h,
					long(ac->World.X), long(ac->World.Y), long(ac->World.Z), int(ac->movecode), int(ac->ai.manoeuvre), int(ac->vel_), int(ac->hdg), int(ac->pitch), int(ac->roll), int(ac->manoeuvretime), int(ac->ai.ManStep));
			}
			for (MobileItemPtr e = MobileList; e; e = e->nextmobile)
			{	nm++; hm.i(int(e->uniqueID.count)); hm.m(&e->World, sizeof(e->World)); hm.i(int(e->hdg)); hm.i(int(e->vel_));
				static const bool perm = getenv("BOB_STATE_HASH_MOB") != 0;
				if (perm) fprintf(stderr, "[shmo] f=%ld id=%d x=%ld y=%ld z=%ld hdg=%d v=%d mc=%d wp=%p\n", sh_f, int(e->uniqueID.count), long(e->World.X), long(e->World.Y), long(e->World.Z), int(e->hdg), int(e->vel_), int(e->movecode), (void*)e->waypoint); }
			fprintf(stderr, "[shash] f=%ld nac=%d nm=%d ac=%016llx fdm=%016llx mob=%016llx rnd=%08lx rc=%u\n", sh_f, nac, nm, ha.h, hf.h, hm.h,
				(unsigned long)Math_Lib.StateHash(), (unsigned)Math_Lib.GetRndCount());
		}
		static int gl_n = -1;
		if (gl_n < 0) { const char* e = getenv("BOB_GROUND_LOG"); gl_n = e ? atoi(e) : 0; }
		if (gl_n > 0 && sh_f % gl_n == 0)
			for (MobileItemPtr e = ACList; e; e = e->nextmobile)
			{
				AirStrucPtr ac = (AirStrucPtr)e;
				if (!ac->fly.pModel || !ac->classtype || ac->movecode == AUTO_SPAREAC) continue;
				COORDS3D gp = ac->World;
				long agl = long(ac->World.Y) - long(_Collide.GroundAltitude(gp));
				{
					const int cg = bob_coarse_ground_cm(ac->World.X, ac->World.Z);
					if (cg >= 0 && long(ac->World.Y) - cg < agl) agl = long(ac->World.Y) - cg; }
				if (agl > 1000) continue;
				fprintf(stderr, "[gnd] f=%ld id=%d pt=%d x=%ld z=%ld agl=%ld hdg=%d p=%d v=%d mc=%d ms=%d sag=%d\n", sh_f, int(ac->uniqueID.count),
					int(ac->classtype->planetext), long(ac->World.X), long(ac->World.Z), agl, int(ac->hdg), int(ac->pitch), int(ac->vel_),
					int(ac->movecode), int(ac->ai.ManStep), int(ac->fly.numinsag));
			}
		if (gl_n > 0 && sh_f % gl_n == 0) { extern void bob_ground_log_sags(long); bob_ground_log_sags(sh_f); }
	}
#endif

#ifdef	_FRAMECOUNT_
	UWord cw=GETFPCW();
	::AfxTrace("Frame: %d\n",frameCount++);
	SETFPCW(cw);	
#endif
}

void TransientItem::MoveAllTrans(WorldStuff& world)
{
	MoveTransList(TransientList, world);
}

static UByte dontmove=0;
#if BOB_LINUX
static void bdg_bomberfix(MobileItemPtr entry)
{
	static unsigned s_bfLeft[64]; static int s_bfNLeft = 0; static AirStrucPtr s_bfLead[64];
	if (entry->Status.size == AirStrucSize && getenv("BOB_TRACE_BOMBERFIX"))
		for (int q = 0; q < s_bfNLeft; q++)
			if (s_bfLeft[q] == entry->uniqueID.count)
			{
				static time_t last[64];
				if (time(0) - last[q] >= 5) { last[q] = time(0);
					AirStrucPtr b = (AirStrucPtr)entry, L = s_bfLead[q];
					const double d = L ? sqrt(double(b->Distance3DSquared(&L->World))) / 100.0 : -1;
					fprintf(stderr, "[bomberfix] uid=0x%x after leaving: movecode %d manoeuvre %d, %.0f m from its old leader uid=0x%x\n",
					        (unsigned)b->uniqueID.count, (int)b->movecode, (int)b->ai.manoeuvre, d, L ? (unsigned)L->uniqueID.count : 0u); }
			}
	if (entry->Status.size == AirStrucSize && !_DPlay.Implemented)
	{
		static int on = -1;
		if (on < 0) { extern int rowan_bdg_int(const char*, int); on = rowan_bdg_int("BOB_BOMBERFIX", 0); }
		AirStrucPtr b = (AirStrucPtr)entry;
		if (getenv("BOB_TRACE_BOMBERFIX") && b->nationality == NAT_LUF && b->classtype->aerobaticfactor == AEROBATIC_LOW)
		{	static unsigned seenU[64]; static int ns = 0; bool f = true;
			for (int q = 0; q < ns; q++) if (seenU[q] == b->uniqueID.count) f = false;
			if (f && ns < 64) { seenU[ns++] = b->uniqueID.count;
				fprintf(stderr, "[bomberfix] bomber uid=0x%x movecode %d anim %d numinsag %d formpos 0x%x\n", (unsigned)b->uniqueID.count,
				        (int)b->movecode, (int)SHAPESTUFF.GetShapePtr(b->shape)->AnimDataSize, (int)b->fly.numinsag, (int)b->formpos); } }
		if (on && b != Persons2::PlayerSeenAC && b != Persons2::PlayerGhostAC && b->nationality == NAT_LUF
			&& b->classtype->aerobaticfactor == AEROBATIC_LOW && b->movecode == AUTO_FOLLOWWP && !b->Status.deadtime
			&& SHAPESTUFF.GetShapePtr(b->shape)->AnimDataSize == AIRCRAFTANIM)
		{
			AircraftAnimData* ad = (AircraftAnimData*)b->Anim;
			static int testAt = -2; static time_t t0 = 0; static int damaged = 0;
			if (testAt == -2) { const char* e = getenv("BOB_TEST_BOMBERDAMAGE_AT"); testAt = e ? atoi(e) : -1; }
			if (testAt >= 0) { if (!t0) t0 = time(0); if (damaged < 3 && time(0) - t0 >= testAt && ad->ENGINELEFT < BS_DAMLV1) {
				ad->ENGINELEFT = BS_DAMLV2; damaged++;
				fprintf(stderr, "[bomberfix] test: left engine of uid=0x%x damaged\n", (unsigned)b->uniqueID.count); } }
			if (ad->ENGINELEFT >= BS_DAMLV1 || ad->ENGINERIGHT >= BS_DAMLV1)
			{
				static unsigned decided[256]; static int nd = 0;
				bool seen = false;
				for (int q = 0; q < nd; q++) if (decided[q] == b->uniqueID.count) seen = true;
				if (!seen && nd < 256)
				{
					decided[nd++] = b->uniqueID.count;
					const bool leave = Math_Lib.rnd(2) == 0;
					if (getenv("BOB_TRACE_BOMBERFIX"))
						fprintf(stderr, "[bomberfix] uid=0x%x engines %d/%d: %s\n", (unsigned)b->uniqueID.count,
						        (int)ad->ENGINELEFT, (int)ad->ENGINERIGHT, leave ? "leaves the formation for home" : "stays in formation");
					if (leave && s_bfNLeft < 64) { s_bfLead[s_bfNLeft] = b->FindFormpos0(); if (s_bfLead[s_bfNLeft] == b) s_bfLead[s_bfNLeft] = b->Follower(); s_bfLeft[s_bfNLeft++] = b->uniqueID.count; }
					if (leave)
					{
						b->BreakForm();
						b->movecode = AUTO_COMBAT;
						b->ai.manoeuvre = MANOEUVRE_SCREWYOUGUYSIMGOINGHOME;
						b->ai.ManStep = 0;
						b->manoeuvretime = 0;
					}
				}
			}
		}
	}
}
#endif

#if BOB_LINUX
static unsigned s_gunHit[512]; static int s_gunHitN = 0;
bool bdg_gunner_silenced(ItemPtr it)
{
	if (!s_gunHitN || !it || it->Status.size != AirStrucSize) return false;
	for (int q = 0; q < s_gunHitN; q++) if (s_gunHit[q] == it->uniqueID.count) {
		static unsigned told[64]; static int nt = 0; bool t = false;
		for (int k = 0; k < nt; k++) if (told[k] == it->uniqueID.count) t = true;
		if (!t && nt < 64 && getenv("BOB_TRACE_GUNNERS")) { told[nt++] = it->uniqueID.count;
			fprintf(stderr, "[gunners] uid=0x%x: turret turn skipped (gunner hit)\n", (unsigned)it->uniqueID.count); }
		return true; }
	return false;
}
static void bdg_gunnerfix(MobileItemPtr entry)
{
	if (entry->Status.size != AirStrucSize || _DPlay.Implemented) return;
	static int on = -1;
	if (on < 0) { extern int rowan_bdg_int(const char*, int); on = rowan_bdg_int("BOB_BOMBERFIX", 0); }
	if (!on) return;
	AirStrucPtr a = (AirStrucPtr)entry;
	if (a == Persons2::PlayerSeenAC || a == Persons2::PlayerGhostAC || a->Status.deadtime) return;
	const ShapeNum vis = a->classtype->visible;
	const bool twoSeat = (vis == JU87 || vis == ME110), bomber = (vis == DO17 || vis == HE11 || vis == JU88);
	if (!twoSeat && !bomber) return;
	if (SHAPESTUFF.GetShapePtr(a->shape)->AnimDataSize != AIRCRAFTANIM) return;
	static unsigned decided[512]; static int nd = 0;
	for (int q = 0; q < nd; q++) if (decided[q] == a->uniqueID.count) return;
	AircraftAnimData* ad = (AircraftAnimData*)a->Anim;
	{
		static int testAt = -2; static time_t t0 = 0; static int n = 0;
		if (testAt == -2) { const char* e = getenv("BOB_TEST_GUNNERDAMAGE_AT"); testAt = e ? atoi(e) : -1; }
		if (testAt >= 0 && n < 3) { if (!t0) t0 = time(0); if (time(0) - t0 >= testAt && ad->CANOPY < BS_DAMLV1) { ad->CANOPY = BS_DAMLV2; n++;
			fprintf(stderr, "[gunners] test: crew area of uid=0x%x hit\n", (unsigned)a->uniqueID.count); } }
	}
	bool stage, hit;
	if (twoSeat)
	{
		stage = (ad->CANOPY > 2 && ad->CANOPY < 0xfd);
		hit = stage;
	}
	else
	{
		const float eng = (ad->ENGINELEFT + ad->ENGINERIGHT) / 2.0f;
		const float wing = (ad->LEFTWINGOUT + ad->LEFTWINGIN + ad->RIGHTWINGOUT + ad->RIGHTWINGIN) / 4.0f;
		stage = (eng > 150.0f || wing > 200.0f || ad->CANOPY > 100);
		hit = stage && (Math_Lib.rnd(vis == HE11 ? 3 : 2) == 0);
	}
	if (!stage) return;
	if (nd < 512) decided[nd++] = a->uniqueID.count;
	if (hit && s_gunHitN < 512) s_gunHit[s_gunHitN++] = a->uniqueID.count;
	if (getenv("BOB_TRACE_GUNNERS"))
		fprintf(stderr, "[gunners] uid=0x%x shape %d engines %d/%d canopy %d: %s\n", (unsigned)a->uniqueID.count, (int)vis,
		        (int)ad->ENGINELEFT, (int)ad->ENGINERIGHT, (int)ad->CANOPY, hit ? "gunner hit -- turret silent" : "gunner unhurt");
}
#endif

#if BOB_LINUX
struct BdgPilot { unsigned id; float F, tiring, roll, tr; float vx, vy, vz, gs, gsus, bo, pull, sax, say, saz; SWord ohdg; bool seen; float ns, rc; bool redo; };
static BdgPilot s_bdg_pil[2048];
static BdgPilot* bdg_pil(AirStrucPtr a, bool create)
{
	const unsigned id = a->uniqueID.count;
	BdgPilot& p = s_bdg_pil[((id * 2654435761u) >> 9) & 2047];
	if (p.id != id) {
		if (!create) return 0;
		unsigned h = id * 2246822519u; h ^= h >> 13;
		p.id = id; p.F = 0; p.roll = 0; p.tr = 0; p.gs = 1.0f; p.gsus = 1.0f; p.bo = 0; p.pull = 1.0f; p.ns = 1.0f; p.rc = 0; p.redo = false; p.sax = 0; p.say = 9.80665f; p.saz = 0; p.seen = false; p.tiring = 0.8f + 0.45f * float(h & 1023) / 1023.0f;
	}
	return &p;
}
bool bdg_fatigue_on() { static int on = -1; if (on < 0) on = getenv("BOB_NO_FATIGUE") ? 0 : 1; return on != 0; }
static float bdg_roll_k(AirStrucPtr a)
{
	switch (a->classtype->visible) {
	case SPIT: return 1.15f;
	case HURR: return 0.9f;
	case ME109: return 1.0f;
	case ME110: return 1.25f;
	default: return 1.4f;
	}
}
static float bdg_q300(AirStrucPtr a)
{
	float s = 1.0f - 2.2558e-5f * float(a->World.Y) * 0.01f; if (s < 0.2f) s = 0.2f;
	const float v = float(a->vel_) / float(VEL_1MPH * 300);
	return v * v * powf(s, 4.2559f);
}
float bdg_pilot_fatigue(AirStrucPtr a) { if (!bdg_fatigue_on()) return 0; BdgPilot* p = bdg_pil(a, false); return p ? p->F : 0; }
static bool bdg_emergency(AirStrucPtr a, const BdgPilot* p) { return a->ai.manoeuvre == MANOEUVRE_LOWALT && !(p && p->bo > 0); }
float bdg_roll_capacity(AirStrucPtr a)
{
	if (!bdg_fatigue_on()) return 1.0f;
	BdgPilot* p = bdg_pil(a, false); const float F = p ? p->F : 0;
	const float need = bdg_roll_k(a) * bdg_q300(a), have = 1.0f - 0.45f * F;
	if (p && p->bo > 0) return 0.0f;
	if (bdg_emergency(a, p)) return 1.0f;
	return ((need > have) ? have / need : 1.0f) * (1.0f - 0.2f * F);
}
static float bdg_g_tol(const BdgPilot& p) { return 5.4f - 0.8f * (p.tiring - 1.0f) - p.F; }
static float bdg_g_lim(AirStrucPtr a, const BdgPilot& p) { return (p.bo > 0) ? 0.0f : bdg_g_tol(p) + ((bdg_flying(a) < SKILL_REGULAR) ? 1.5f : 0.0f); }
static float bdg_g_inst(AirStrucPtr a, const BdgPilot& p)
{
	const float lim = bdg_g_lim(a, p); if (lim <= 1.0f) return lim;
	float f = (lim - p.gsus) / (lim - 1.0f); if (f < 0) f = 0; if (f > 1) f = 1;
	return lim + 1.5f * f;
}
float bdg_g_limit(AirStrucPtr a)
{ if (!bdg_fatigue_on()) return 99.0f; BdgPilot* p = bdg_pil(a, false); return !p || bdg_emergency(a, p) ? 99.0f : bdg_g_inst(a, *p); }
bool bob_fai_all();
static bool bdg_gtol_new() { static int o = -1; if (o < 0) o = (bob_fai_all() && !(getenv("BOB_GTOL") && !strcmp(getenv("BOB_GTOL"), "0"))) ? 1 : 0; return o != 0; }
static long s_bdg_gtolN[4];
static float bdg_gneg_tol(const BdgPilot& p) { return -2.5f + 0.5f * p.F; }
bool bdg_pilot_cant_aim(AirStrucPtr a)
{	if (!bdg_gtol_new() || !bdg_fatigue_on()) return false; BdgPilot* p = bdg_pil(a, false); if (!p) return false;
	return p->bo > 0 || p->rc > 0 || p->gsus > bdg_g_tol(*p) + 0.3f || p->ns < bdg_gneg_tol(*p) - 0.3f; }
bool bdg_blacked_out(AirStrucPtr a) { if (!bdg_fatigue_on()) return false; BdgPilot* p = bdg_pil(a, false); return p && p->bo > 0; }
float bdg_g_capacity(AirStrucPtr a)
{ if (!bdg_fatigue_on()) return 1.0f; BdgPilot* p = bdg_pil(a, false); return !p || bdg_emergency(a, p) ? 1.0f : (p->bo > 0) ? 0.0f : p->pull; }
void bdg_fatigue_roll(AirStrucPtr a, float rollfrac) { if (bdg_fatigue_on()) { BdgPilot* p = bdg_pil(a, true); if (rollfrac > p->roll) p->roll = rollfrac; } }
struct BdgTom { unsigned bandit; float acq, turn, crisp, best, peak, win, tr; SWord broll, bhdg; float bvx, bvy, bvz, bg, pt; int nref, pman; unsigned char fail[128], ok[128]; float w3[3], rrs; bool seen; };
static BdgTom s_bdg_tom[2048];
static BdgTom* bdg_tom(AirStrucPtr me, bool create)
{
	BdgPilot* p = bdg_pil(me, create);
	return p ? &s_bdg_tom[p - s_bdg_pil] : 0;
}
static float bdg_tom_skill(AirStrucPtr me)
{
	const int s = me->ai.combatskill;
	return (s >= SKILL_ACE) ? 1.0f : (s >= SKILL_VETERAN) ? 0.85f : (s >= SKILL_REGULAR) ? 0.7f : 0.4f;
}
float bdg_tom_knowledge(AirStrucPtr me)
{
	if (!bdg_fatigue_on()) return 0; BdgTom* t = bdg_tom(me, false);
	return (t && me->ai.unfriendly && t->bandit == me->ai.unfriendly->uniqueID.count) ? t->acq * bdg_tom_skill(me) : 0;
}
float bdg_tom_turn(AirStrucPtr me) { BdgTom* t = bdg_tom(me, false); const float k = bdg_tom_knowledge(me); return t ? 1.0f + (t->turn - 1.0f) * k : 1.0f; }
float bdg_tom_crisp(AirStrucPtr me) { BdgTom* t = bdg_tom(me, false); const float k = bdg_tom_knowledge(me); return t ? 1.0f + (t->crisp - 1.0f) * k : 1.0f; }
bool bdg_tom_threatened(AirStrucPtr me)
{
	if (!me->ai.unfriendly || me->ai.unfriendly->Status.size != AIRSTRUCSIZE) return false;
	AirStrucPtr b = AirStrucPtr(me->ai.unfriendly);
	const float dx = float(me->World.X - b->World.X), dy = float(me->World.Y - b->World.Y), dz = float(me->World.Z - b->World.Z);
	const float r = sqrtf(dx * dx + dy * dy + dz * dz); if (r > 100000.0f || r < 1.0f) return false;
	const float bv = sqrtf(float(b->vel_x) * b->vel_x + float(b->vel_y) * b->vel_y + float(b->vel_z) * b->vel_z) + 1.0f;
	const float mv = sqrtf(float(me->vel_x) * me->vel_x + float(me->vel_y) * me->vel_y + float(me->vel_z) * me->vel_z) + 1.0f;
	const float nose = (dx * b->vel_x + dy * b->vel_y + dz * b->vel_z) / (r * bv);
	const float tail = (dx * me->vel_x + dy * me->vel_y + dz * me->vel_z) / (r * mv);
	return nose > 0.766f && tail > 0.342f;
}
static int bdg_tom_need(AirStrucPtr me) { const int s = me->ai.combatskill; return (s >= SKILL_VETERAN) ? 1 : (s >= SKILL_REGULAR) ? 2 : 3; }
bool bdg_tom_failed(AirStrucPtr me, int man)
{
	if (!bdg_fatigue_on() || getenv("BOB_NO_TOM") || man < 0 || man >= 128) return false;
	BdgTom* t = bdg_tom(me, false);
	return t && me->ai.unfriendly && t->bandit == me->ai.unfriendly->uniqueID.count && t->fail[man] >= t->ok[man] + bdg_tom_need(me);
}
void bdg_tom_tried(AirStrucPtr me, int man) { BdgTom* t = bdg_tom(me, false); if (t && man >= 0 && man < 128) { t->pman = man; t->pt = 8.0f; } }
static void bdg_tom_tick(AirStrucPtr me, BdgPilot* p, float dt, float myg)
{
	BdgTom& t = s_bdg_tom[p - s_bdg_pil];
	AirStrucPtr b = (me->ai.unfriendly && me->ai.unfriendly->Status.size == AIRSTRUCSIZE) ? AirStrucPtr(me->ai.unfriendly) : 0;
	if (!b) { t.acq -= dt / 300.0f; if (t.acq < 0) t.acq = 0; return; }
	if (t.bandit != b->uniqueID.count) { t.bandit = b->uniqueID.count; t.acq = 0; t.turn = 1; t.crisp = 1; t.best = 0; t.peak = 0; t.win = 0; t.tr = 0; t.bg = 1; t.rrs = 0; t.nref = 0; t.pt = 0; t.pman = -1; memset(t.fail, 0, sizeof t.fail); memset(t.ok, 0, sizeof t.ok); t.seen = false; }
	if (t.pt > 0 && (t.pt -= dt) <= 0 && t.pman >= 0) {
		const bool still = bdg_tom_threatened(me);
		unsigned char& c = still ? t.fail[t.pman] : t.ok[t.pman]; if (c < 255) c++;
		if (getenv("BOB_TRACE_TOM")) fprintf(stderr, "[tom] id=%u learn man=%d %s (failed %d, worked %d)\n", p->id, t.pman, still ? "FAILED" : "worked", t.fail[t.pman], t.ok[t.pman]);
		t.pman = -1;
	}
	const float dx = float(b->World.X - me->World.X), dy = float(b->World.Y - me->World.Y), dz = float(b->World.Z - me->World.Z);
	const bool sees = (dx * dx + dy * dy + dz * dz < 2.5e5f * 2.5e5f) && p->bo <= 0;
	const float bvx = float(b->vel_x) * 1e-4f, bvy = float(b->vel_y) * 1e-4f, bvz = float(b->vel_z) * 1e-4f;
	if (sees && t.seen) {
		t.acq += dt * bdg_tom_skill(me) / 90.0f; if (t.acq > 1) t.acq = 1;
		const float rr = fabsf(float(SWord(SWord(b->roll) - t.broll))) * 5.4932e-3f / dt;
		if (rr < 720.0f) t.rrs += (rr - t.rrs) * (dt < 0.3f ? dt / 0.3f : 1.0f);
		if (rr < 720.0f && t.rrs > t.peak) t.peak = t.rrs;
		const float ax = (bvx - t.bvx) / dt, ay = (bvy - t.bvy) / dt + 9.80665f, az = (bvz - t.bvz) / dt;
		float bg = sqrtf(ax * ax + ay * ay + az * az) / 9.80665f; if (bg > 9.0f) bg = 9.0f;
		t.bg += (bg - t.bg) * (dt < 1.0f ? dt : 1.0f); bg = t.bg;
		const float bw = fabsf(float(SWord(SWord(b->hdg) - t.bhdg))) * 5.4932e-3f / dt;
		const float mw = fabsf(float(SWord(SWord(me->hdg) - p->ohdg))) * 5.4932e-3f / dt;
		if (bg > 2.5f && myg > 2.5f && bw < 60.0f && mw > 5.0f && mw < 60.0f && bw > 5.0f)
			t.turn += (bw / mw - t.turn) * dt / 20.0f;
		if ((t.win += dt) >= 8.0f) {
			if (t.peak > 30.0f) {
				if (t.nref < 6) { t.best = (t.best * t.nref + t.peak) / (t.nref + 1); t.w3[t.nref % 3] = t.peak; t.nref++; }
				else {
					t.w3[t.nref % 3] = t.peak; t.nref++;
					const float m = (t.w3[0] > t.w3[1]) ? ((t.w3[0] > t.w3[2]) ? t.w3[0] : t.w3[2]) : ((t.w3[1] > t.w3[2]) ? t.w3[1] : t.w3[2]);
					if (m > t.best) t.best = m;
					t.crisp += (m / t.best - t.crisp) * 0.25f;
				}
			}
			t.peak = 0; t.win = 0;
		}
	}
	t.broll = SWord(b->roll); t.bhdg = SWord(b->hdg); t.bvx = bvx; t.bvy = bvy; t.bvz = bvz; t.seen = true;
	static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_TOM") ? 1 : 0;
	if (tr && (t.tr += dt) >= 5.0f) {
		t.tr = 0;
		fprintf(stderr, "[tom] id=%u skill=%d bandit=%u shape=%d sees=%d acq=%.2f know=%.2f turn=%.2f crisp=%.2f best=%.0f\n", p->id,
		        int(me->ai.combatskill), t.bandit, int(b->classtype->visible), int(sees), t.acq, bdg_tom_knowledge(me), t.turn, t.crisp, t.best);
	}
}
enum { TC_OTHER, TC_TURN, TC_EXTEND, TC_VERT, TC_BOOM, TC_DIVE, TC_DEF, TC_N };
static const char* const s_tc_name[TC_N] = { "other", "turn", "extend", "vertical", "boom", "dive", "defence" };
struct BdgTact { unsigned id, bandit; int cls, man, ccls, cman, npend, pcls[2]; bool fl, pfail[2], pshort[2]; float t0, ct0, lt, snap, mysnap, until[2];
                 int chances, hits, mych, rep; unsigned char fail[TC_N], ok[TC_N];
                 float rt0, rlt, rvx, rvy, rvz, rroll, gmax, rmax; int rman; bool rdone; };
static BdgTact s_bdg_tact[1024];
static bool bdg_tact_tr() { static int t = -1; if (t < 0) t = getenv("BOB_TRACE_TACT") ? 1 : 0; return t != 0; }
bool bdg_tact_adapt_on() { static int on = -1; if (on < 0) on = getenv("BOB_NO_TACT_ADAPT") ? 0 : 1; return on != 0; }
static BdgTact& bdg_tact(AirStrucPtr a)
{
	BdgTact& m = s_bdg_tact[((a->uniqueID.count * 2654435761u) >> 9) & 1023];
	if (m.id != a->uniqueID.count) { memset(&m, 0, sizeof m); m.id = a->uniqueID.count; m.cls = m.ccls = -1; }
	return m;
}
int bdg_tact_class(int man)
{
	switch (man)
	{
	case MANOEUVRE_TURNINGFIGHT: case MANOEUVRE_REVERSETURN: case MANOEUVRE_SCISSORS: case MANOEUVRE_MILDSCISSORS: case MANOEUVRE_LAGROLL:
	case MANOEUVRE_LAZYTURN: case MANOEUVRE_LUFBERRY: case MANOEUVRE_STAYWITHPREY: case MANOEUVRE_LEADPURSUIT: case MANOEUVRE_LAGPURSUIT:
	case MANOEUVRE_CLIMBTURN: case MANOEUVRE_TURNTOHDGANDPITCH: case MANOEUVRE_INTERCEPTHIGH: case MANOEUVRE_INTERCEPTLOW:
		return TC_TURN;
	case MANOEUVRE_EXTENSION: case MANOEUVRE_GAINSPEED: case MANOEUVRE_MOVEAWAY: case MANOEUVRE_STRAIGHTANDLEVEL:
		return TC_EXTEND;
	case MANOEUVRE_ZOOM: case MANOEUVRE_GAINHEIGHT: case MANOEUVRE_IMMELMANNTURN: case MANOEUVRE_IMMELMANN: case MANOEUVRE_VERTICALLOOP:
	case MANOEUVRE_STALLTURN: case MANOEUVRE_UPANDUNDER: case MANOEUVRE_CLIMBFORHOME:
		return TC_VERT;
	case MANOEUVRE_DIVEANDZOOM: case MANOEUVRE_SLASHINGATTACK: case MANOEUVRE_HEADONATTACK:
		return TC_BOOM;
	case MANOEUVRE_STEEPDIVE: case MANOEUVRE_SPLITS: case MANOEUVRE_DIVINGSPIN: case MANOEUVRE_STRAIGHTDIVE: case MANOEUVRE_DIVEFORHOME:
	case MANOEUVRE_BREAKLOW:
		return TC_DIVE;
	case MANOEUVRE_BREAK90: case MANOEUVRE_BREAKHIGH: case MANOEUVRE_BREAKTURN: case MANOEUVRE_JINK: case MANOEUVRE_PANICTURN:
	case MANOEUVRE_UNBALANCEDFLIGHT: case MANOEUVRE_HIGBARRELROLL: case MANOEUVRE_BARRELROLLATTACK: case MANOEUVRE_SPINOUT:
		return TC_DEF;
	}
	return TC_OTHER;
}
static int bdg_tact_need(AirStrucPtr me) { const int s = me->ai.combatskill; return (s >= SKILL_VETERAN) ? 1 : (s >= SKILL_REGULAR) ? 2 : 3; }
static void bdg_tact_verdict(AirStrucPtr me, BdgTact& m, int cls, bool failed, float t)
{
	if (cls < 0 || cls >= TC_N) return;
	unsigned char& c = failed ? m.fail[cls] : m.ok[cls]; if (c < 255) c++;
	if (bdg_tact_tr()) fprintf(stderr, "[tact] t=%.1f id=%u v %u verdict %s %s (failed %d, worked %d)\n", double(t), m.id, m.bandit, s_tc_name[cls],
	                           failed ? "FAILED" : "worked", int(m.fail[cls]), int(m.ok[cls]));
}
static void bdg_tact_mark(BdgTact& m) { m.fl = true; for (int k = 0; k < m.npend; k++) m.pfail[k] = true; }
static void bdg_tact_close(AirStrucPtr me, BdgTact& m, float t)
{
	if (m.cls < 0) return;
	if (bdg_tact_tr()) fprintf(stderr, "[tact] t=%.1f id=%u v %u end %s man=%d %.1f s chances=%d hits=%d mychances=%d\n", double(t), m.id, m.bandit,
	                           s_tc_name[m.cls], m.man, double(t - m.t0), m.chances, m.hits, m.mych);
	if (m.fl) { bdg_tact_verdict(me, m, m.cls, true, t); return; }
	if (m.npend == 2) { if (m.pfail[0] || !m.pshort[0]) bdg_tact_verdict(me, m, m.pcls[0], m.pfail[0], t); m.pcls[0] = m.pcls[1]; m.pfail[0] = m.pfail[1]; m.pshort[0] = m.pshort[1]; m.until[0] = m.until[1]; m.npend = 1; }
	m.pcls[m.npend] = m.cls; m.pfail[m.npend] = false; m.pshort[m.npend] = t - m.t0 < 3.0f; m.until[m.npend] = t + 5.0f; m.npend++;
}
bool bdg_tact_burnt(AirStrucPtr me, int cls)
{
	if (!bdg_tact_adapt_on() || cls < 0 || cls >= TC_N || !me->ai.unfriendly) return false;
	BdgTact& m = bdg_tact(me);
	if (m.bandit != me->ai.unfriendly->uniqueID.count) return false;
	int f = m.fail[cls];
	if (m.cls == cls && m.fl) f++;
	for (int k = 0; k < m.npend; k++) if (m.pcls[k] == cls && m.pfail[k]) f++;
	return f >= int(m.ok[cls]) + bdg_tact_need(me);
}
void bdg_tact_hit(AirStrucPtr victim, ItemPtr shooter)
{
	if (!victim || !shooter || shooter->Status.size != AIRSTRUCSIZE) return;
	BdgTact& m = s_bdg_tact[((victim->uniqueID.count * 2654435761u) >> 9) & 1023];
	if (m.id != victim->uniqueID.count || m.bandit != shooter->uniqueID.count) return;
	m.hits++; bdg_tact_mark(m);
	if (m.rt0 <= 0.0f && (float(shooter->World.X - victim->World.X) * victim->vel_x + float(shooter->World.Y - victim->World.Y) * victim->vel_y
	                      + float(shooter->World.Z - victim->World.Z) * victim->vel_z) < 0.0f) m.rt0 = float(mobileitem::timeofday) * 0.01f;
	if (bdg_tact_tr()) fprintf(stderr, "[tact] t=%.1f id=%u v %u hit during %s (hits %d)\n", double(mobileitem::timeofday) * 0.01, m.id, m.bandit,
	                           m.cls >= 0 ? s_tc_name[m.cls] : "-", m.hits);
}
void bdg_tact_frame(AirStrucPtr me, int fcls, int fman)
{
	AirStrucPtr b = (me->ai.unfriendly && me->ai.unfriendly->Status.size == AIRSTRUCSIZE) ? AirStrucPtr(me->ai.unfriendly) : AirStrucPtr(0);
	if (!b || b->Status.deaded || b->Status.deadtime) return;
	BdgTact& m = bdg_tact(me);
	const float t = float(mobileitem::timeofday) * 0.01f;
	float dt = t - m.lt; if (dt < 0.0f || dt > 0.5f) dt = 0.0f; m.lt = t;
	if (m.bandit != b->uniqueID.count)
	{	const unsigned id = m.id; memset(&m, 0, sizeof m); m.id = id; m.bandit = b->uniqueID.count; m.cls = m.ccls = -1; m.lt = t;
		if (bdg_tact_tr()) fprintf(stderr, "[tact] t=%.1f id=%u nat=%d type=%d skill=%d new opponent %u type=%d\n", double(t), id, int(me->nationality),
		                           int(me->classtype->visible), int(me->ai.combatskill), m.bandit, int(b->classtype->visible)); }
	for (int k = 0; k < m.npend; )
		if (t >= m.until[k]) { if (m.pfail[k] || !m.pshort[k]) bdg_tact_verdict(me, m, m.pcls[k], m.pfail[k], t); for (int j = k + 1; j < m.npend; j++) { m.pcls[j - 1] = m.pcls[j]; m.pfail[j - 1] = m.pfail[j]; m.pshort[j - 1] = m.pshort[j]; m.until[j - 1] = m.until[j]; } m.npend--; }
		else k++;
	const int man = fcls < 0 ? int(me->ai.manoeuvre) : fman, cls = fcls < 0 ? bdg_tact_class(man) : fcls;
	if (cls != m.cls)
	{	if (cls != m.ccls) { m.ccls = cls; m.cman = man; m.ct0 = t; }
		else if (t - m.ct0 >= 1.0f || m.cls < 0)
		{	bdg_tact_close(me, m, t);
			int pf = m.fail[cls], po = m.ok[cls]; for (int k = 0; k < m.npend; k++) if (m.pcls[k] == cls && m.pfail[k]) pf++;
			if (pf > 0) m.rep++;
			m.cls = cls; m.man = m.cman; m.t0 = m.ct0; m.fl = false; m.chances = m.hits = m.mych = 0;
			if (bdg_tact_tr())
			{	const float dx = float(b->World.X - me->World.X) * 0.01f, dy = float(b->World.Y - me->World.Y) * 0.01f, dz = float(b->World.Z - me->World.Z) * 0.01f;
				fprintf(stderr, "[tact] t=%.1f id=%u v %u start %s man=%d path=%s failed-before=%d worked-before=%d%s R=%.0f dh=%.0f v=%.0f vb=%.0f\n", double(t), m.id, m.bandit,
				        s_tc_name[cls], m.man, fcls < 0 ? "rowan" : "fai", pf, po, pf > 0 ? " REPEAT-AFTER-FAIL" : "", double(sqrtf(dx * dx + dy * dy + dz * dz)), double(-dy),
				        double(me->vel_) * 1e-4, double(b->vel_) * 1e-4); } }
	}
	else m.ccls = cls;
	if (bdg_tact_tr() && m.rt0 > 0.0f && !m.rdone)
	{	const float vx = float(me->vel_x) * 1e-4f, vy = float(me->vel_y) * 1e-4f, vz = float(me->vel_z) * 1e-4f, rl = float(SWord(me->roll)) * (360.0f / 65536.0f);
		if (m.rlt <= 0.0f) { m.rlt = t; m.rvx = vx; m.rvy = vy; m.rvz = vz; m.rroll = rl; m.rman = int(me->ai.manoeuvre); }
		else if (t - m.rlt >= 0.1f)
		{	const float h = t - m.rlt, ax = (vx - m.rvx) / h, ay = (vy - m.rvy) / h + 9.80665f, az = (vz - m.rvz) / h;
			const float g = sqrtf(ax * ax + ay * ay + az * az) / 9.80665f; float dr = rl - m.rroll; if (dr > 180.0f) dr -= 360.0f; if (dr < -180.0f) dr += 360.0f;
			const float rr = fabsf(dr) / h; if (g > m.gmax) m.gmax = g; if (rr > m.rmax) m.rmax = rr;
			m.rlt = t; m.rvx = vx; m.rvy = vy; m.rvz = vz; m.rroll = rl; }
		if (t - m.rt0 >= 2.0f) { m.rdone = true; fprintf(stderr, "[tact] t=%.1f id=%u v %u react2s gmax=%.2f rollmax=%.0f man_at_shot=%d man_now=%d\n", double(t), m.id, m.bandit,
		                                             double(m.gmax), double(m.rmax), m.rman, int(me->ai.manoeuvre)); } }
	if (dt <= 0.0f) return;
	const float dx = float(me->World.X - b->World.X), dy = float(me->World.Y - b->World.Y), dz = float(me->World.Z - b->World.Z);
	const float r = sqrtf(dx * dx + dy * dy + dz * dz) + 1.0f;
	if (r > 65000.0f) { m.snap = m.mysnap = 0.0f; return; }
	const float bv = sqrtf(float(b->vel_x) * b->vel_x + float(b->vel_y) * b->vel_y + float(b->vel_z) * b->vel_z) + 1.0f;
	const float mv = sqrtf(float(me->vel_x) * me->vel_x + float(me->vel_y) * me->vel_y + float(me->vel_z) * me->vel_z) + 1.0f;
	const float bata = (dx * b->vel_x + dy * b->vel_y + dz * b->vel_z) / (r * bv);
	const float ata = -(dx * me->vel_x + dy * me->vel_y + dz * me->vel_z) / (r * mv);
	extern int bob_ai_los(AirStrucPtr, AirStrucPtr, float*, float*);
	if (bata > 0.9945f && bob_ai_los(b, me, NULL, NULL) == 0) { const bool was = m.snap >= 0.25f; m.snap += dt; if (!was && m.snap >= 0.25f)
		{	m.chances++; bdg_tact_mark(m); if (m.rt0 <= 0.0f && ata < 0.0f) m.rt0 = t;
			if (bdg_tact_tr()) fprintf(stderr, "[tact] t=%.1f id=%u v %u opponent chance during %s R=%.0f\n", double(t), m.id, m.bandit, m.cls >= 0 ? s_tc_name[m.cls] : "-", double(r) * 0.01); } }
	else m.snap = 0.0f;
	if (ata > 0.9945f) { const bool was = m.mysnap >= 0.25f; m.mysnap += dt; if (!was && m.mysnap >= 0.25f)
		{	m.mych++;
			if (bdg_tact_tr()) fprintf(stderr, "[tact] t=%.1f id=%u v %u my chance during %s R=%.0f\n", double(t), m.id, m.bandit, m.cls >= 0 ? s_tc_name[m.cls] : "-", double(r) * 0.01); } }
	else m.mysnap = 0.0f;
}
extern int bob_ai_los(AirStrucPtr eye, AirStrucPtr trg, float* azo, float* elo);
#if BOB_LINUX
extern "C" { extern int g_sortie_gen; void bob_sortie_tick(AirStrucPtr); }
static int simt_reset_flag = 0;
#endif
bool bdg_tact_path_on(int fai)
{
	static int r = -1, f = -1;
	if (r < 0) { const char* e = getenv("BOB_TACT_ADAPT_ROWAN"); r = (e && e[0] == '0') ? 0 : 1; e = getenv("BOB_TACT_ADAPT_FAI"); f = (e && e[0] == '0') ? 0 : 1; }
	return bdg_tact_adapt_on() && (fai ? f : r) != 0;
}
void bdg_tact_picture(AirStrucPtr me, AirStrucPtr b, float& R, float& dE, float& bata, bool& seen, float& agl)
{
	const float dx = float(me->World.X - b->World.X) * 0.01f, dy = float(me->World.Y - b->World.Y) * 0.01f, dz = float(me->World.Z - b->World.Z) * 0.01f;
	R = sqrtf(dx * dx + dy * dy + dz * dz) + 0.1f;
	const float v = float(me->vel_) * 1e-4f, vb = float(b->vel_) * 1e-4f;
	dE = dy + (v * v - vb * vb) / 19.62f;
	const float bx = float(b->vel_x) * 1e-4f, by = float(b->vel_y) * 1e-4f, bz = float(b->vel_z) * 1e-4f, bv = sqrtf(bx * bx + by * by + bz * bz) + 0.1f;
	bata = (dx * bx + dy * by + dz * bz) / (R * bv);
	seen = R < 3000.0f && bob_ai_los(b, me, NULL, NULL) == 0;
	agl = float(me->World.Y - Land_Scape.GetGroundLevel(me)) * 0.01f;
}
static bool bdg_gdef_on();
int bdg_tact_choose(AirStrucPtr me, int cls, const char** why)
{
	AirStrucPtr b = (me->ai.unfriendly && me->ai.unfriendly->Status.size == AIRSTRUCSIZE) ? AirStrucPtr(me->ai.unfriendly) : AirStrucPtr(0);
	if (!b || !b->classtype || !me->classtype) return -1;
	float R, dE, bata, agl; bool seen; bdg_tact_picture(me, b, R, dE, bata, seen, agl);
	const int mv = int(me->classtype->visible), bv = int(b->classtype->visible);
	const bool mE = mv == ME109 || mv == ME110, bE = bv == ME109 || bv == ME110, mA = mv == SPIT || mv == HURR, bA = bv == SPIT || bv == HURR;
	const int style = (mE && bA) ? 1 : (mA && bE) ? -1 : 0;
	int pref[5], n = 0;
	if (style > 0)
	{	if (me->AircraftDamaged() || dE < -300.0f)	{ *why = "damaged or low energy: dive away";	pref[n++] = TC_DIVE; pref[n++] = TC_VERT; pref[n++] = TC_EXTEND; }
		else if (!seen && dE >= 0.0f)				{ *why = "unseen: attack from above";		pref[n++] = TC_BOOM; pref[n++] = TC_VERT; pref[n++] = TC_DIVE; }
		else if ((R > 1500.0f || bata < 0.5f) && (!bdg_gdef_on() || (dE >= 300.0f && R > 1000.0f)))	{ *why = "climb away, re-engage from above";	pref[n++] = TC_VERT; pref[n++] = TC_BOOM; pref[n++] = TC_DIVE; pref[n++] = TC_EXTEND; }
		else										{ *why = "close and seen: dive out of range";	pref[n++] = TC_DIVE; pref[n++] = TC_VERT; pref[n++] = TC_EXTEND; }
	}
	else if (style < 0)	{ *why = "angles fighter: turn, else vertical";	pref[n++] = TC_TURN; pref[n++] = TC_VERT; pref[n++] = TC_DIVE; }
	else				{ *why = "similar types";						pref[n++] = TC_TURN; pref[n++] = TC_VERT; pref[n++] = TC_BOOM; pref[n++] = TC_DIVE; }
	BdgTact& m = bdg_tact(me);
	int best = -1, bnet = 1 << 20;
	for (int k = 0; k < n; k++)
	{	const int c = pref[k];
		if (c == cls || (c == TC_DIVE && agl < 1200.0f)) continue;
		if (!bdg_tact_burnt(me, c)) return c;
		const int net = int(m.fail[c]) - int(m.ok[c]); if (net < bnet) { bnet = net; best = c; }
	}
	if (best >= 0 && bnet < int(m.fail[cls]) - int(m.ok[cls])) { *why = "all burnt: the least failed"; return best; }
	return -1;
}
int bdg_tact_adapt(AirStrucPtr me, int man)
{
	if (!bdg_tact_path_on(0)) return man;
	const int cls = bdg_tact_class(man);
	if (bdg_tact_tr() && cls != TC_OTHER && cls != TC_DEF) { BdgTact& q = bdg_tact(me); fprintf(stderr, "[tact] t=%.1f id=%u v %u pick %s man=%d burnt=%d failed=%d worked=%d\n", double(mobileitem::timeofday) * 0.01, q.id, q.bandit, s_tc_name[cls], man, int(bdg_tact_burnt(me, cls)), int(q.fail[cls]), int(q.ok[cls])); }
	if (cls == TC_OTHER || cls == TC_DEF || !bdg_tact_burnt(me, cls)) return man;
	const char* why = ""; const int c = bdg_tact_choose(me, cls, &why);
	if (c < 0) return man;
	AirStrucPtr b = AirStrucPtr(me->ai.unfriendly);
	const float dx = float(me->World.X - b->World.X) * 0.01f, dy = float(me->World.Y - b->World.Y) * 0.01f, dz = float(me->World.Z - b->World.Z) * 0.01f;
	const float R = sqrtf(dx * dx + dy * dy + dz * dz);
	int nm = man;
	switch (c)
	{	case TC_DIVE:	nm = MANOEUVRE_STEEPDIVE; break;
		case TC_VERT:	nm = (R < 1500.0f && me->vel_ > 2 * me->classtype->minvel) ? MANOEUVRE_ZOOM : MANOEUVRE_GAINHEIGHT; break;
		case TC_BOOM:	nm = MANOEUVRE_DIVEANDZOOM; break;
		case TC_EXTEND:	nm = MANOEUVRE_EXTENSION; break;
		case TC_TURN:	nm = MANOEUVRE_TURNINGFIGHT; break;
	}
	BdgTact& m = bdg_tact(me);
	if (bdg_tact_tr()) fprintf(stderr, "[tact] t=%.1f id=%u v %u ADAPT drops %s man=%d (failed %d, worked %d, skill %d) -> %s man=%d: %s\n", double(mobileitem::timeofday) * 0.01,
	                           m.id, m.bandit, s_tc_name[cls], man, int(m.fail[cls]), int(m.ok[cls]), int(me->ai.combatskill), s_tc_name[c], nm, why);
	return nm;
}
static bool bdg_gdef_on() { static int on = -1; if (on < 0) on = getenv("BOB_NO_GUNS_DEF") ? 0 : 1; return on != 0; }
bool bdg_gdef_route() { return bdg_gdef_on(); }
static bool bdg_gdef_tr() { static int t = -1; if (t < 0) t = getenv("BOB_TRACE_GDEF") ? 1 : 0; return t != 0; }
static bool bdg_mb_on() { static int on = -1; if (on < 0) on = getenv("BOB_NO_MAXBREAK") ? 0 : 1; return on != 0; }
static bool bdg_ext_on()
{ static int on = -1; if (on < 0) { const char* e = getenv("BOB_GDEF_EXTEND"); on = ((e && e[0] == '0') || getenv("BOB_NO_GDEF_EXTEND")) ? 0 : 1; } return on != 0 && bdg_gdef_on() && bdg_mb_on(); }
struct BdgGdef { unsigned id, bandit; float seen, since, last, chk, trig, brk0, pa, pt, gpk, ei, jk0, jbank; int step, setman, bside, nj; float ext0, wt; int wsign; float clrlast; int clearing; float bunt0, blast, bei, bpt, bgam; int bst; float xei, xpt, xpg; int xon; float pullR, seenR, hwck; int hw; float pR, pRt, pvc, pvct; int run; float brk8; };
static BdgGdef s_bdg_gdef[1024];
static bool bdg_sep_on();
static bool bdg_a7_slow(AirStrucPtr me);
static BdgGdef& bdg_gdef(AirStrucPtr a, AirStrucPtr b)
{
	BdgGdef& m = s_bdg_gdef[((a->uniqueID.count * 2654435761u) >> 9) & 1023];
	if (m.id != a->uniqueID.count || m.bandit != b->uniqueID.count)
	{	memset(&m, 0, sizeof m); m.id = a->uniqueID.count; m.bandit = b->uniqueID.count; m.seen = m.since = m.last = -1e9f; m.chk = -1e9f; }
	return m;
}
static bool bdg_gdef_applies(AirStrucPtr me, AirStrucPtr b)
{
	if (!bdg_gdef_on() || !me || !b || b->Status.size != AIRSTRUCSIZE || !me->classtype || !b->classtype) return false;
	if (b->Status.deaded || b->Status.deadtime || me->Status.deadtime || b->nationality == me->nationality) return false;
	const int v = int(me->classtype->visible);
	if (v != ME109 && v != ME110) return false;
	return b->classtype->aerobaticfactor != AEROBATIC_LOW && me->ai.combatskill >= 30;
}
static bool bdg_gdef_geom(AirStrucPtr me, AirStrucPtr b, bool shot, float& R, float& bata, float& vc)
{
	const float dx = float(b->World.X - me->World.X) * 0.01f, dy = float(b->World.Y - me->World.Y) * 0.01f, dz = float(b->World.Z - me->World.Z) * 0.01f;
	R = sqrtf(dx * dx + dy * dy + dz * dz) + 0.1f;
	const float mx = float(me->vel_x) * 1e-4f, my = float(me->vel_y) * 1e-4f, mz = float(me->vel_z) * 1e-4f;
	const float bx = float(b->vel_x) * 1e-4f, by = float(b->vel_y) * 1e-4f, bz = float(b->vel_z) * 1e-4f;
	const float vm = sqrtf(mx * mx + my * my + mz * mz) + 0.1f, vb = sqrtf(bx * bx + by * by + bz * bz) + 0.1f;
	const float off = (dx * mx + dy * my + dz * mz) / (R * vm);
	bata = -(dx * bx + dy * by + dz * bz) / (R * vb);
	vc = -((bx - mx) * dx + (by - my) * dy + (bz - mz) * dz) / R;
	if (shot) return R < 1200.0f && bata > 0.7f;
	return R < 1000.0f && off < 0.0f && (vc > 0.0f || bata > 0.866f);
}
static bool bdg_gdef_hard(int man)
{	return man == MANOEUVRE_BREAKTURN || man == MANOEUVRE_BREAK90 || man == MANOEUVRE_BREAKHIGH || man == MANOEUVRE_BREAKLOW || man == MANOEUVRE_JINK
	    || man == MANOEUVRE_HIGBARRELROLL || man == MANOEUVRE_PANICTURN || man == MANOEUVRE_BAILOUT || man == MANOEUVRE_SPINRECOVERY
	    || man == MANOEUVRE_COLLISIONAVOIDANCE; }
static bool bdg_gdef_dive(int man)
{	return man == MANOEUVRE_STEEPDIVE || man == MANOEUVRE_STRAIGHTDIVE || man == MANOEUVRE_SPLITS || man == MANOEUVRE_DIVINGSPIN; }
static int bdg_gdef_pick(AirStrucPtr me, BdgGdef& m, float t, float R, float bata)
{
	if (t - m.last > 8.0f) m.step = 0;
	const float agl = float(me->World.Y - Land_Scape.GetGroundLevel(me)) * 0.01f;
	int nm;
	const bool slow = me->vel_ < (me->classtype->minvel * 13) / 10;
	if (slow && agl > 600.0f)		nm = MANOEUVRE_STEEPDIVE;
	else if (m.step == 0)			{ nm = MANOEUVRE_BREAKTURN; m.trig = m.brk0 = t; m.bside = 0; }
	else if (R < 400.0f && bata > 0.94f)	nm = bdg_a7_slow(me) ? MANOEUVRE_EXTENSION : MANOEUVRE_JINK;
	else if (bdg_mb_on())			nm = (!bdg_sep_on() && agl > (bdg_ext_on() ? 2500.0f : 1500.0f)) ? MANOEUVRE_STEEPDIVE : MANOEUVRE_EXTENSION;
	else if ((m.step & 1) && agl > 1500.0f)	nm = MANOEUVRE_STEEPDIVE;
	else							nm = MANOEUVRE_JINK;
	m.step++; m.last = t; m.setman = nm; m.clearing = 0;
	return nm;
}
static void bdg_gdef_set(AirStrucPtr me, int nm)
{	me->ai.manoeuvre = MANOEUVRE(nm); me->ai.ManStep = PHASE0; me->SetManoeuvreTime(0); }
struct BdgMbGeo { float R, aot, phi, bata, lat, vm, agl, myroll; };
static bool bdg_a6_on();
static bool bdg_a7_on() { static int on = -1; if (on < 0) { const char* e = getenv("BOB_GDEF_A7"); on = ((e && e[0] == '0') || getenv("BOB_NO_GDEF_A7")) ? 0 : 1; } return on != 0 && bdg_a6_on(); }
static float bdg_a7_env(const char* n, float d) { const char* e = getenv(n); return e ? float(atof(e)) : d; }
static float bdg_a7_env_c(const char* n, float d)
{	static const char* k[16]; static float v[16]; static int nk = 0;
	for (int i = 0; i < nk; i++) if (k[i] == n) return v[i];
	const float x = bdg_a7_env(n, d); if (nk < 16) { k[nk] = n; v[nk++] = x; } return x; }
static bool bdg_a7_lvl() { static int on = -1; if (on < 0) on = bdg_a7_env("BOB_A7_LVL", 1.0f) != 0.0f ? 1 : 0; return on != 0 && bdg_a7_on(); }
static float bdg_a7_vj() { static float v = -1.0f; if (v < 0.0f) v = bdg_a7_env("BOB_A7_VJ", 85.0f); return bdg_a7_on() ? v : 0.0f; }
static float bdg_a7_ease() { static float v = -1.0f; if (v < 0.0f) v = bdg_a7_env("BOB_A7_EASE", 0.0f); return bdg_a7_on() ? v : 0.0f; }
static float bdg_a7_hlow() { static float v = -1.0f; if (v < 0.0f) v = bdg_a7_env("BOB_A7_HLOW", 2500.0f); return v; }
static float bdg_a7_weave() { static float v = -1.0f; if (v < 0.0f) v = bdg_a7_env("BOB_A7_WEAVE", 70.0f); return bdg_a7_on() ? v : 0.0f; }
static bool bdg_a7_zone2() { static int on = -1; if (on < 0) on = bdg_a7_env("BOB_A7_ZONE2", 1.0f) != 0.0f ? 1 : 0; return on != 0 && bdg_a7_on(); }
static bool bdg_a7_slow(AirStrucPtr me) { return bdg_a7_on() && float(me->vel_) * 1e-4f < bdg_a7_vj(); }
static bool bdg_a8_on() { static int on = -1; if (on < 0) { const char* e = getenv("BOB_GDEF_A8"); on = ((e && e[0] == '0') || getenv("BOB_NO_GDEF_A8")) ? 0 : 1; } return on != 0 && bdg_a7_on(); }
static void bdg_a8_sample(BdgGdef& m, float t, float R)
{	if (!bdg_a8_on()) return;
	const float win = bdg_a7_env_c("BOB_A8_WIN", 6.0f);
	if (m.pRt > 0.0f && t - m.pRt >= 1.0f && t - m.pRt <= win)
	{	const float r = (m.pR - R) / (t - m.pRt);
		m.pvc = (m.pvct > 0.0f && t - m.pvct < 4.0f) ? 0.5f * (m.pvc + r) : r; m.pvct = t; m.pR = R; m.pRt = t; }
	else if (m.pRt <= 0.0f || t - m.pRt > win || t < m.pRt) { m.pR = R; m.pRt = t; } }
static bool bdg_a8_pvc_ok(const BdgGdef& m, float t) { return m.pvct > 0.0f && t >= m.pvct && t - m.pvct < bdg_a7_env_c("BOB_A8_MEM", 6.0f); }
static bool bdg_a8_pilot(AirStrucPtr me) { return bdg_a8_on() && float(me->ai.combatskill) >= bdg_a7_env_c("BOB_A8_SKILL", 180.0f); }
static bool bdg_a8_run(AirStrucPtr me, BdgGdef& m, float t, float R)
{	bool run = false;
	if (bdg_a8_on() && float(me->ai.combatskill) >= bdg_a7_env_c("BOB_A8_SKILL", 180.0f) && m.setman == MANOEUVRE_EXTENSION && int(me->ai.manoeuvre) == MANOEUVRE_EXTENSION
	    && !m.clearing && R >= 100.0f)
		run = !(bdg_a8_pvc_ok(m, t) && m.pvc > bdg_a7_env_c("BOB_A8_VC", 2.0f));
	if (run != (m.run != 0))
	{	m.run = run ? 1 : 0;
		if (bdg_gdef_tr()) fprintf(stderr, "[a8] t=%.2f id=%u v %u RUN %s R=%.0f pvc=%.1f (%s) v=%.0f\n", double(t), m.id, m.bandit, run ? "on" : "off", double(R), double(m.pvc),
		                           bdg_a8_pvc_ok(m, t) ? "seen" : "stale", double(me->vel_) * 1e-4); }
	return run; }
static float bdg_a7_lvlbank(AirStrucPtr me, const BdgMbGeo& o)
{	PMODEL pm = me->fly.pModel;
	float g = float(pm->NettForce.y / (pm->Mass * GRAVITY)); if (g < 1.5f) g = 1.5f;
	const float gam = asinf(fmaxf(-1.0f, fminf(1.0f, float(me->vel_y) * 1e-4f / o.vm))) * 57.2958f;
	static float pk = -1.0f; if (pk < 0.0f) pk = bdg_a7_env("BOB_A7_PK", 0.08f);
	float c = (cosf(gam / 57.2958f) - pk * gam) / g; if (c > 0.9f) c = 0.9f; if (c < -0.17f) c = -0.17f;
	return acosf(c) * 57.2958f; }
static void bdg_mb_geo(AirStrucPtr me, AirStrucPtr b, BdgMbGeo& o)
{
	const float fx0 = float(me->vel_x) * 1e-4f, fy0 = float(me->vel_y) * 1e-4f, fz0 = float(me->vel_z) * 1e-4f;
	const float vm = sqrtf(fx0 * fx0 + fy0 * fy0 + fz0 * fz0) + 0.1f, fx = fx0 / vm, fy = fy0 / vm, fz = fz0 / vm;
	const float Lx = float(b->World.X - me->World.X) * 0.01f, Ly = float(b->World.Y - me->World.Y) * 0.01f, Lz = float(b->World.Z - me->World.Z) * 0.01f;
	const float R = sqrtf(Lx * Lx + Ly * Ly + Lz * Lz) + 0.1f;
	float rx = fz, rz = -fx; { const float n = sqrtf(rx * rx + rz * rz) + 1e-4f; rx /= n; rz /= n; }
	const float ux = fy * rz, uy = fz * rx - fx * rz, uz = -fy * rx;
	const float lat = Lx * rx + Lz * rz, up = Lx * ux + Ly * uy + Lz * uz, along = Lx * fx + Ly * fy + Lz * fz;
	const float bvx = float(b->vel_x) * 1e-4f, bvy = float(b->vel_y) * 1e-4f, bvz = float(b->vel_z) * 1e-4f, bv = sqrtf(bvx * bvx + bvy * bvy + bvz * bvz) + 0.1f;
	o.R = R; o.vm = vm; o.lat = lat;
	o.phi = atan2f(lat, up) * 57.2958f;
	o.aot = acosf(fmaxf(-1.0f, fminf(1.0f, -along / R))) * 57.2958f;
	o.bata = -(Lx * bvx + Ly * bvy + Lz * bvz) / (R * bv);
	o.myroll = float(SWord(me->roll)) * (360.0f / 65536.0f);
	o.agl = float(me->World.Y - Land_Scape.GetGroundLevel(me)) * 0.01f;
}
static void bdg_mb_pull(AirStrucPtr me, BdgGdef& m, SWord dr, float t)
{
	ACMMODEL& ACM = *me->fly.pAcmModel; PMODEL pm = me->fly.pModel;
	me->ai.desiredroll = ANGLES(Angles(UWord(dr)));
	ACM.FastRoll(FP(UWord(dr)));
	ACM.Thrust(100);
	ACM.SetRudder(0);
	float droll = float(dr) * (360.0f / 65536.0f) - float(pm->fRoll * 57.2958); while (droll > 180.0f) droll -= 360.0f; while (droll < -180.0f) droll += 360.0f; droll = fabsf(droll);
	const float s = float(me->ai.combatskill) / 255.0f;
	extern float bdg_g_limit(AirStrucPtr);
	float glim = bdg_g_limit(me); if (glim > 7.0f) glim = 7.0f;
	float gT = glim * (0.7f + 0.3f * s);
	if (droll > 40.0f) gT = 2.5f; else if (droll > 15.0f) gT = 2.5f + (gT - 2.5f) * (40.0f - droll) / 25.0f;
	if (bdg_a7_lvl() && droll > 15.0f)
	{	float cr = fabsf(cosf(float(pm->fRoll))); if (cr < 0.4f) cr = 0.4f; const float gl = 1.0f / cr; if (gT > gl) gT = gl; }
	{ const float ge = bdg_a7_ease(); if (ge > 0.0f && m.pullR > 400.0f && gT > ge) { float f = (m.pullR - 400.0f) / 300.0f; if (f > 1.0f) f = 1.0f; gT -= (gT - ge) * f; } }
	FP aoa = pm->MainPlaneList->aoa[0][0]; if (pm->MainPlaneList->aoa[1][0] * pm->MainPlaneList->aoa[1][0] > aoa * aoa) aoa = pm->MainPlaneList->aoa[1][0];
	const float a = float(aoa), g = float(pm->NettForce.y / (pm->Mass * GRAVITY)), a0 = -0.0175f;
	const float aMax = float(pm->MainPlaneList->ACMmaxaoa) * (0.75f + 0.25f * s);
	float aT = (g > 0.5f) ? a0 + (a - a0) * gT / g : aMax; if (aT > aMax) aT = aMax; if (aT < -0.035f) aT = -0.035f;
	const float dt = (m.pt > 0.0f && t - m.pt > 0.001f && t - m.pt < 0.2f) ? t - m.pt : 0.0f, rate = dt > 0.0f ? (a - m.pa) / dt : 0.0f;
	if (t - m.pt > 0.001f) { m.pa = a; m.pt = t; }
	const float emax = float(ACM.MaxElevatorForTightTurn);
	const float pd = 2.5e5f * (a - aT) + 5.0e4f * rate;
	const float eu = m.ei + pd, di = 1.2e6f * (a - aT) * dt;
	if (!((eu <= -emax && di < 0.0f) || (eu >= 0.5f * emax && di > 0.0f))) m.ei += di;
	if (m.ei < -emax) m.ei = -emax; if (m.ei > 0.5f * emax) m.ei = 0.5f * emax;
	float e = m.ei + pd;
	if (e < -emax) e = -emax; if (e > 0.5f * emax) e = 0.5f * emax;
	ACM.SetElevator(int(e));
	if (g > m.gpk) m.gpk = g;
}
static AirStrucPtr bdg_mb_bandit(AirStrucPtr me, BdgGdef*& mp)
{
	mp = 0;
	if (!bdg_gdef_on() || !bdg_mb_on() || !me || !me->fly.pAcmModel || !me->fly.pModel) return 0;
	BdgGdef& m = s_bdg_gdef[((me->uniqueID.count * 2654435761u) >> 9) & 1023];
	if (m.id != me->uniqueID.count) return 0;
	mp = &m;
	AirStrucPtr b = (me->ai.unfriendly && me->ai.unfriendly->Status.size == AIRSTRUCSIZE) ? AirStrucPtr(me->ai.unfriendly) : AirStrucPtr(0);
	return (b && b->uniqueID.count == m.bandit && !b->Status.deadtime) ? b : AirStrucPtr(0);
}
static void bdg_mb_separate(AirStrucPtr me, BdgGdef& m, float t, const BdgMbGeo& o, const char* what, float el, const char* why, int nm)
{
	if (nm < 0) nm = (!bdg_sep_on() && o.agl > (bdg_ext_on() ? 2500.0f : 1200.0f)) ? MANOEUVRE_STEEPDIVE : MANOEUVRE_EXTENSION;
	if (bdg_gdef_tr()) fprintf(stderr, "[mbrk] t=%.2f id=%u v %u END %s +%.2f %s -> %d R=%.0f aot=%.0f bata=%.0f v=%.0f gpk=%.2f agl=%.0f\n", double(t), m.id, m.bandit, what, double(el), why, nm,
	                           double(o.R), double(o.aot), double(acosf(fmaxf(-1.f, fminf(1.f, o.bata))) * 57.3f), double(o.vm), double(m.gpk), double(o.agl));
	m.brk0 = m.jk0 = 0.0f; m.step++; m.last = t; m.setman = nm; bdg_gdef_set(me, nm);
	if (nm == MANOEUVRE_JINK) m.jk0 = -1.0f;
}
bool bdg_maxbreak_fly(AirStrucPtr me)
{
	BdgGdef* mp; AirStrucPtr b = bdg_mb_bandit(me, mp);
	if (!mp || mp->brk0 <= 0.0f) return false;
	BdgGdef& m = *mp;
	const float t = float(mobileitem::timeofday) * 0.01f, el = t - m.brk0;
	if (!b || el < 0.0f || el > 6.0f)
	{	if (bdg_gdef_tr()) fprintf(stderr, "[mbrk] t=%.2f id=%u break dropped at +%.2f (target %s)\n", double(t), m.id, double(el), b ? "kept" : "gone");
		m.brk0 = 0.0f; return false; }
	BdgMbGeo o; bdg_mb_geo(me, b, o);
	if (me->ai.ManStep == PHASE0 || m.bside == 0)
	{	m.bside = (fabsf(o.lat) > 0.1f * o.R) ? (o.lat > 0.0f ? 1 : -1) : (fabsf(o.myroll) > 10.0f ? (o.myroll > 0.0f ? 1 : -1) : 1);
		me->ai.ManStep = PHASE1; me->SetManoeuvreTime(600); m.pt = -1.0f; m.gpk = 0.0f; m.ei = float(me->fly.pModel->Elevator); m.nj = 0;
		if (bdg_gdef_tr()) fprintf(stderr, "[mbrk] t=%.2f id=%u v %u START skill=%d R=%.0f aot=%.0f phi=%.0f side=%d v=%.0f roll=%.0f\n", double(t), m.id, m.bandit,
		                           int(me->ai.combatskill), double(o.R), double(o.aot), double(o.phi), m.bside, double(o.vm), double(o.myroll)); }
	const char* why = 0; int nm = -1;
	if (el >= 0.8f && (o.aot > 120.0f || (o.aot > 60.0f && o.bata < 0.94f)))	why = o.aot > 120.0f ? "he is in my forward hemisphere" : "angle-off high, his nose off me";
	else if (el >= 1.5f && o.R < 450.0f && o.bata > 0.9945f)	{ why = "he holds his firing position: out of plane"; nm = MANOEUVRE_JINK; }
	else if (el >= 4.0f)								why = "4 s";
	else if (el >= 1.0f && me->vel_ < (me->classtype->minvel * 12) / 10)	why = "too slow";
	else if (el >= 1.0f && bdg_a7_slow(me))					why = "slow: unload (a7)";
	if (why && nm == MANOEUVRE_JINK && bdg_a7_slow(me)) nm = -1;
	if (why) { bdg_mb_separate(me, m, t, o, "break", el, why, nm); return true; }
	float bank = fabsf(o.phi); if (bank < 60.0f) bank = 60.0f; if (bank > 135.0f) bank = 135.0f;
	if (bdg_ext_on() && o.agl < 1500.0f && bank > 100.0f) bank = 100.0f;
	if (float(m.bside) * o.phi < 0.0f) bank = 90.0f;
	if (bdg_a7_lvl()) { const float lb = bdg_a7_lvlbank(me, o); if (o.agl < bdg_a7_hlow() || bank < lb) bank = lb; }
	m.pullR = o.R;
	bdg_mb_pull(me, m, SWord(float(m.bside) * bank * (65536.0f / 360.0f)), t);
	return true;
}
static bool bdg_a6_on();
bool bdg_maxjink_fly(AirStrucPtr me)
{
	BdgGdef* mp; AirStrucPtr b = bdg_mb_bandit(me, mp);
	if (!mp) return false;
	BdgGdef& m = *mp;
	const float t = float(mobileitem::timeofday) * 0.01f;
	if (m.jk0 == 0.0f && me->ai.ManStep == PHASE0 && m.setman == MANOEUVRE_JINK && t >= m.last && t - m.last < 1.0f) m.jk0 = -1.0f;
	if (m.jk0 == 0.0f) return false;
	if (!b) { m.jk0 = 0.0f; return false; }
	BdgMbGeo o; bdg_mb_geo(me, b, o);
	if (m.jk0 < 0.0f || t - m.jk0 >= 2.0f)
	{	if (m.jk0 > 0.0f)
		{	if (o.bata < 0.94f || o.R > 600.0f || m.nj >= 3 || me->vel_ < (me->classtype->minvel * 12) / 10)
			{	bdg_mb_separate(me, m, t, o, "jink", t - m.jk0, o.bata < 0.94f ? "his nose off me" : o.R > 600.0f ? "out of his range" : m.nj >= 3 ? "3 jinks" : "too slow", -1); return true; } }
		if (bdg_a7_slow(me)) { bdg_mb_separate(me, m, t, o, "jink", m.jk0 > 0.0f ? t - m.jk0 : 0.0f, "slow: unload (a7)", MANOEUVRE_EXTENSION); return true; }
		float cur = o.myroll, a1 = cur + 90.0f, a2 = cur - 90.0f;
		while (a1 > 180.0f) a1 -= 360.0f; while (a2 < -180.0f) a2 += 360.0f;
		const bool low = o.agl < (bdg_ext_on() ? 2000.0f : 1000.0f);
		float nb = (fabsf(a1) > fabsf(a2)) == !low ? a1 : a2;
		if (nb > 150.0f) nb = 150.0f; if (nb < -150.0f) nb = -150.0f;
		if (low && bdg_a6_on()) { float a = fabsf(nb); if (a < 70.0f) a = 70.0f; if (a > 100.0f) a = 100.0f; nb = nb < 0.0f ? -a : a; }
		m.jbank = nb; m.jk0 = t; m.nj++; m.pt = -1.0f; m.ei = float(me->fly.pModel->Elevator); if (m.nj == 1) m.gpk = 0.0f;
		me->ai.ManStep = PHASE1; me->SetManoeuvreTime(600); m.setman = MANOEUVRE_JINK; m.last = t;
		if (bdg_gdef_tr()) fprintf(stderr, "[mbrk] t=%.2f id=%u v %u JINK %d roll %.0f -> %.0f R=%.0f bata=%.0f v=%.0f agl=%.0f\n", double(t), m.id, m.bandit, m.nj, double(cur), double(nb),
		                           double(o.R), double(acosf(fmaxf(-1.f, fminf(1.f, o.bata))) * 57.3f), double(o.vm), double(o.agl)); }
	else if (t - m.jk0 >= 0.8f && o.bata < 0.94f)
	{	bdg_mb_separate(me, m, t, o, "jink", t - m.jk0, "his nose off me", -1); return true; }
	float jb = m.jbank;
	if (bdg_a7_lvl()) { const float lb = bdg_a7_lvlbank(me, o); if (o.agl < bdg_a7_hlow() || fabsf(jb) < lb) jb = jb < 0.0f ? -lb : lb; }
	m.pullR = o.R;
	bdg_mb_pull(me, m, SWord(jb * (65536.0f / 360.0f)), t);
	return true;
}
static bool bdg_ext_vuln(AirStrucPtr me, int c)
{	return c == MANOEUVRE_GAINHEIGHT || c == MANOEUVRE_ZOOM || c == MANOEUVRE_GAINSPEED || c == MANOEUVRE_CLIMBTURN || c == MANOEUVRE_LAZYTURN
	    || c == MANOEUVRE_STALLTURN || c == MANOEUVRE_STRAIGHTANDLEVEL || c == MANOEUVRE_TURNINGFIGHT || c == MANOEUVRE_MOVEAWAY
	    || c == MANOEUVRE_LOOKROUND || c == MANOEUVRE_DIVEANDZOOM || c == MANOEUVRE_EXTENSION || (c == MANOEUVRE_LOWALT && me->vel_y >= 0); }
static bool bdg_ext_guard(AirStrucPtr me, AirStrucPtr b, BdgGdef& m, float t, float sk, float R, float vc)
{
	if (!bdg_ext_on() || t - m.seen > 10.0f + 15.0f * sk) return false;
	const int c = int(me->ai.manoeuvre);
	if (c == MANOEUVRE_EXTENSION && m.setman == MANOEUVRE_EXTENSION && m.ext0 > 0.0f && !m.clearing) return false;
	if (R > 1800.0f || !bdg_ext_vuln(me, c)) return false;
	if (vc < 5.0f && !(bdg_sep_on() && vc > -5.0f && R < 1200.0f)) return false;
	const float dx = float(b->World.X - me->World.X), dy = float(b->World.Y - me->World.Y), dz = float(b->World.Z - me->World.Z);
	if (dx * float(me->vel_x) + dy * float(me->vel_y) + dz * float(me->vel_z) >= 0.0f) return false;
	const float agl = float(me->World.Y - Land_Scape.GetGroundLevel(me)) * 0.01f;
	if (c == MANOEUVRE_LOWALT && agl < 150.0f) return false;
	if (bdg_gdef_tr()) fprintf(stderr, "[ext] t=%.2f id=%u v %u GUARD man=%d R=%.0f vc=%.0f seen %.1f s ago agl=%.0f v=%.0f\n", double(t), m.id, m.bandit, c, double(R), double(vc),
	                           double(t - m.seen), double(agl), double(me->vel_) * 1e-4);
	m.brk0 = m.jk0 = 0.0f; m.ext0 = 0.0f; m.clearing = 0; m.setman = MANOEUVRE_EXTENSION; m.last = t; bdg_gdef_set(me, MANOEUVRE_EXTENSION);
	return true;
}
static bool bdg_ext_clear(AirStrucPtr me, BdgGdef& m, float t, float sk)
{
	if (!bdg_ext_on() || m.ext0 > 0.0f || t - m.seen < 3.0f || t - m.seen > 120.0f || t - m.clrlast < 10.0f - 5.0f * sk) return false;
	const int c = int(me->ai.manoeuvre);
	if (c == MANOEUVRE_EXTENSION || c == MANOEUVRE_LOWALT || !bdg_ext_vuln(me, c)) return false;
	if (float(me->World.Y - Land_Scape.GetGroundLevel(me)) * 0.01f < 300.0f) return false;
	m.clrlast = t; m.brk0 = m.jk0 = 0.0f; m.ext0 = 0.0f; m.clearing = 1; m.setman = MANOEUVRE_EXTENSION; m.last = t; bdg_gdef_set(me, MANOEUVRE_EXTENSION);
	if (bdg_gdef_tr()) fprintf(stderr, "[ext] t=%.2f id=%u v %u CLEAR man=%d last saw him %.1f s ago\n", double(t), m.id, m.bandit, c, double(t - m.seen));
	return true;
}
bool bdg_ext_holds(AirStrucPtr me)
{	if (!bdg_ext_on() || !me) return false;
	const BdgGdef& m = s_bdg_gdef[((me->uniqueID.count * 2654435761u) >> 9) & 1023];
	const float t = float(mobileitem::timeofday) * 0.01f;
	return m.id == me->uniqueID.count && m.setman == MANOEUVRE_EXTENSION && int(me->ai.manoeuvre) == MANOEUVRE_EXTENSION && m.ext0 > 0.0f && t >= m.ext0 && t - m.ext0 < 45.0f; }
bool bdg_ext_keeps_lost(AirStrucPtr ac, AirStrucPtr u)
{	if (!bdg_ext_on() || !ac || !u || !ac->classtype || !u->classtype || u->classtype->aerobaticfactor == AEROBATIC_LOW) return false;
	const int v = int(ac->classtype->visible); if (v != ME109 && v != ME110) return false;
	const BdgGdef& m = s_bdg_gdef[((ac->uniqueID.count * 2654435761u) >> 9) & 1023];
	const float t = float(mobileitem::timeofday) * 0.01f;
	const bool keep = m.id == ac->uniqueID.count && m.bandit == u->uniqueID.count && t >= m.seen && t - m.seen < 120.0f;
	if (keep && bdg_gdef_tr()) { static float s_last = -1e9f; if (t - s_last > 5.0f || t < s_last) { s_last = t; fprintf(stderr, "[ext] t=%.2f id=%u lost %u astern %.1f s ago: stays in the fight\n", double(t), m.id, m.bandit, double(t - m.seen)); } }
	return keep; }
static bool bdg_sep_on() { static int on = -1; if (on < 0) on = (getenv("BOB_NO_GDEF_SEP") || getenv("BOB_NO_GDEF_BUNT")) ? 0 : 1; return on != 0 && bdg_ext_on(); }
static float bdg_bunt_need(AirStrucPtr me)
{	const float vx = float(me->vel_x) * 1e-4f, vy = float(me->vel_y) * 1e-4f, vz = float(me->vel_z) * 1e-4f, v2 = vx * vx + vy * vy + vz * vz + 1e-3f;
	const float cg = sqrtf(vx * vx + vz * vz) / sqrtf(v2); return v2 / (9.81f * 3.0f) * (1.0f - cg) - (vy < 0.0f ? vy : 0.0f) * 1.5f + 250.0f; }
static bool bdg_a6_on() { static int on = -1; if (on < 0) { const char* e = getenv("BOB_GDEF_A6"); on = ((e && e[0] == '0') || getenv("BOB_NO_GDEF_A6")) ? 0 : 1; } return on != 0 && bdg_sep_on(); }
static float bdg_g_now(AirStrucPtr me) { PMODEL pm = me->fly.pModel; return float(pm->NettForce.y / (pm->Mass * GRAVITY)); }
static void bdg_g_hold(AirStrucPtr me, BdgGdef& m, float gT, float t)
{
	ACMMODEL& ACM = *me->fly.pAcmModel; PMODEL pm = me->fly.pModel;
	if (gT < -1.0f) gT = -1.0f; if (gT > 4.0f) gT = 4.0f;
	const float g = bdg_g_now(me), emax = float(ACM.MaxElevatorForTightTurn);
	if (!m.xon) { m.xon = 1; m.xei = float(pm->Elevator); m.xpt = -1.0f; m.xpg = g; }
	const float dt = (m.xpt > 0.0f && t - m.xpt > 0.001f && t - m.xpt < 0.2f) ? t - m.xpt : 0.0f, gd = dt > 0.0f ? (g - m.xpg) / dt : 0.0f;
	if (t - m.xpt > 0.001f) { m.xpt = t; m.xpg = g; }
	const float err = g - gT;
	m.xei += 1.5e4f * err * dt; if (m.xei > 0.5f * emax) m.xei = 0.5f * emax; if (m.xei < -0.6f * emax) m.xei = -0.6f * emax;
	float e = m.xei + 1.5e3f * err + 4.0e2f * gd; if (e > 0.5f * emax) e = 0.5f * emax; if (e < -0.6f * emax) e = -0.6f * emax;
	ACM.SetElevator(int(e));
	if (bdg_gdef_tr() && getenv("BOB_TRACE_GHOLD")) { static float s_l = -1e9f; if (t - s_l > 0.1f || t < s_l) { s_l = t; fprintf(stderr, "[ghold] t=%.2f id=%u g=%.2f gT=%.2f gd=%.1f e=%.0f ei=%.0f emax=%.0f\n", double(t), m.id, double(g), double(gT), double(gd), double(e), double(m.xei), double(emax)); } }
}
static void bdg_path_hold(AirStrucPtr me, BdgGdef& m, float pd, float bank, float t, float gmin)
{
	ACMMODEL& ACM = *me->fly.pAcmModel;
	const float vx = float(me->vel_x) * 1e-4f, vy = float(me->vel_y) * 1e-4f, vz = float(me->vel_z) * 1e-4f, v = sqrtf(vx * vx + vy * vy + vz * vz) + 0.1f;
	const float gam = asinf(fmaxf(-1.0f, fminf(1.0f, vy / v))) * 57.2958f, roll = float(SWord(me->roll)) * (360.0f / 65536.0f);
	ACM.FastRoll(FP(UWord(SWord(bank * (65536.0f / 360.0f)))));
	if (fabsf(roll) > 100.0f) { bdg_g_hold(me, m, 0.5f, t); return; }
	float cb = cosf(roll / 57.2958f); if (cb < 0.5f) cb = 0.5f;
	float gT = (cosf(gam / 57.2958f) + 0.08f * (pd - gam)) / cb; if (gT < gmin) gT = gmin;
	if (fabsf(roll) > 60.0f && fabsf(bank) < 60.0f && gT > 1.5f) gT = 1.5f;
	bdg_g_hold(me, m, gT, t);
}
static bool bdg_bunt_fly(AirStrucPtr me, BdgGdef& m, AirStrucPtr b, const BdgMbGeo& o, float vc, float t, float sk)
{
	const float vy = float(me->vel_y) * 1e-4f, gam = asinf(fmaxf(-1.0f, fminf(1.0f, vy / o.vm))) * 57.2958f;
	if (m.bst == 0)
	{	if (!bdg_sep_on() || m.clearing || t - m.blast < 20.0f || o.aot > 50.0f || o.R > 1200.0f || o.R < (bdg_a6_on() ? 100.0f : 150.0f) || o.agl < 1800.0f || gam < -15.0f
		    || me->vel_ < (me->classtype->minvel * 3) / 2) return false;
		m.bst = 1; m.bunt0 = t; m.bpt = -1.0f; m.bei = float(me->fly.pModel->Elevator); m.bgam = -(30.0f + 10.0f * sk);
		if (bdg_gdef_tr()) fprintf(stderr, "[bunt] t=%.2f id=%u v %u START R=%.0f aot=%.0f v=%.0f agl=%.0f gam=%.0f\n", double(t), m.id, m.bandit, double(o.R), double(o.aot), double(o.vm), double(o.agl), double(gam));
	}
	const float el = t - m.bunt0;
	const char* why = 0;
	if (o.agl < bdg_bunt_need(me) + (bdg_a7_on() ? bdg_a7_env_c("BOB_A7_BUNTM", 900.0f) : 500.0f)) why = "height";
	else if (o.vm > (bdg_a6_on() ? 200.0f + 20.0f * sk : 190.0f)) why = "speed";
	else if (o.R > 1800.0f && vc < 0.0f) why = "out of his range";
	else if (el > 25.0f) why = "time";
	if (why)
	{	if (bdg_gdef_tr()) fprintf(stderr, "[bunt] t=%.2f id=%u v %u END +%.1f %s R=%.0f vc=%.0f v=%.0f agl=%.0f gam=%.0f\n", double(t), m.id, m.bandit, double(el), why, double(o.R), double(vc), double(o.vm), double(o.agl), double(gam));
		m.bst = 0; m.blast = t; return false; }
	ACMMODEL& ACM = *me->fly.pAcmModel; PMODEL pm = me->fly.pModel;
	ACM.Thrust(100); ACM.SetRudder(0);
	me->SetManoeuvreTime(1000);
	if (m.bst == 1 && (gam <= m.bgam || el > 10.0f))
	{	m.bst = 2; if (bdg_gdef_tr()) fprintf(stderr, "[bunt] t=%.2f id=%u DIVE +%.1f gam=%.0f v=%.0f agl=%.0f R=%.0f\n", double(t), m.id, double(el), double(gam), double(o.vm), double(o.agl), double(o.R)); }
	if (m.bst == 1)
	{
		me->ai.desiredroll = ANGLES_0Deg; ACM.FastRoll(FP(0));
		const float g = float(pm->NettForce.y / (pm->Mass * GRAVITY)), gT = -(0.5f + 0.5f * sk);
		if (bdg_a6_on())
		{	bdg_g_hold(me, m, gT, t);
			if (bdg_gdef_tr()) { static float s_l = -1e9f; if (t - s_l > 0.5f || t < s_l) { s_l = t; fprintf(stderr, "[bunt] t=%.2f id=%u push g=%.2f gam=%.0f v=%.0f (a6)\n", double(t), m.id, double(g), double(gam), double(o.vm)); } }
			return true; }
		const float dt = (m.bpt > 0.0f && t - m.bpt > 0.001f && t - m.bpt < 0.2f) ? t - m.bpt : 0.0f; if (t - m.bpt > 0.001f) m.bpt = t;
		const float emax = float(ACM.MaxElevatorForTightTurn), err = g - gT;
		m.bei += 3.0e4f * err * dt; if (m.bei > 0.6f * emax) m.bei = 0.6f * emax; if (m.bei < -0.5f * emax) m.bei = -0.5f * emax;
		float e = m.bei + 6.0e3f * err; if (e > 0.6f * emax) e = 0.6f * emax; if (e < -0.5f * emax) e = -0.5f * emax;
		ACM.SetElevator(int(e));
		if (bdg_gdef_tr()) { static float s_l = -1e9f; if (t - s_l > 0.5f || t < s_l) { s_l = t; fprintf(stderr, "[bunt] t=%.2f id=%u push g=%.2f gam=%.0f e=%.0f v=%.0f\n", double(t), m.id, double(g), double(gam), double(e), double(o.vm)); } }
	}
	else
	{	if (bdg_a6_on()) { bdg_path_hold(me, m, m.bgam, 0.0f, t, -1.0f); return true; }
		ACM.FastRoll(FP(0)); ACM.VelPitch(FP(UWord(SWord(m.bgam * (65536.0f / 360.0f))))); }
	return true;
}
bool bdg_ext_fly(AirStrucPtr me)
{
	if (!bdg_ext_on() || !me || !me->fly.pAcmModel || !me->fly.pModel || !me->classtype) return false;
	BdgGdef& m = s_bdg_gdef[((me->uniqueID.count * 2654435761u) >> 9) & 1023];
	const float t = float(mobileitem::timeofday) * 0.01f;
	if (bdg_a6_on() && me->ai.ManStep == PHASE0 && int(me->ai.manoeuvre) == MANOEUVRE_EXTENSION && !(m.id == me->uniqueID.count && m.setman == MANOEUVRE_EXTENSION))
	{
		AirStrucPtr ub = (me->ai.unfriendly && me->ai.unfriendly->Status.size == AIRSTRUCSIZE) ? AirStrucPtr(me->ai.unfriendly) : AirStrucPtr(0);
		if (ub && bdg_gdef_applies(me, ub))
		{	BdgGdef& mm = bdg_gdef(me, ub); mm.setman = MANOEUVRE_EXTENSION; mm.last = t; mm.ext0 = 0.0f; mm.clearing = 0; mm.brk0 = mm.jk0 = 0.0f;
			if (bdg_gdef_tr()) fprintf(stderr, "[ext] t=%.2f id=%u v %u ADOPT Rowan's extension\n", double(t), mm.id, mm.bandit); } }
	if (m.id != me->uniqueID.count || m.setman != MANOEUVRE_EXTENSION) return false;
	AirStrucPtr b = (me->ai.unfriendly && me->ai.unfriendly->Status.size == AIRSTRUCSIZE) ? AirStrucPtr(me->ai.unfriendly) : AirStrucPtr(0);
	if (b && (b->uniqueID.count != m.bandit || b->Status.deadtime)) b = 0;
	if (m.ext0 <= 0.0f)
	{	if (!b || me->ai.ManStep != PHASE0 || t < m.last || t - m.last >= 1.0f) return false;
		m.ext0 = m.wt = t; m.xon = 0; m.wsign = (m.wsign > 0) ? -1 : 1; me->ai.ManStep = PHASE1; me->SetManoeuvreTime(3000); m.bst = 0;
		if (m.clearing) m.wt = t + 100.0f;
		if (bdg_gdef_tr()) fprintf(stderr, "[ext] t=%.2f id=%u v %u START R=%.0f v=%.0f agl=%.0f\n", double(t), m.id, m.bandit,
		                           double(me->Distance3D(&b->World)) * 0.01, double(me->vel_) * 1e-4, double(me->World.Y - Land_Scape.GetGroundLevel(me)) * 0.01); }
	if (!b) { m.ext0 = 0.0f; return false; }
	BdgMbGeo o; bdg_mb_geo(me, b, o);
	const float Lx = float(b->World.X - me->World.X) * 0.01f, Ly = float(b->World.Y - me->World.Y) * 0.01f, Lz = float(b->World.Z - me->World.Z) * 0.01f;
	const float vc = -((float(b->vel_x) - float(me->vel_x)) * Lx + (float(b->vel_y) - float(me->vel_y)) * Ly + (float(b->vel_z) - float(me->vel_z)) * Lz) * 1e-4f / o.R;
	const float el = t - m.ext0, sk = float(me->ai.combatskill) / 255.0f;
	const char* why = 0;
	if (m.clearing)
	{	if (el >= 2.5f)
		{	if (bdg_gdef_tr()) fprintf(stderr, "[ext] t=%.2f id=%u v %u CLEAR END %s R=%.0f aot=%.0f\n", double(t), m.id, m.bandit, t - m.seen < 0.5f ? "saw him" : "nothing", double(o.R), double(o.aot));
			m.ext0 = 0.0f; m.clearing = 0; m.setman = 0; m.last = t; me->ai.manoeuvre = MANOEUVRE_SELECT; me->ai.ManStep = PHASE0; return true; }
		ACMMODEL& AC = *me->fly.pAcmModel; AC.Thrust(100);
		AC.FastRoll(FP(UWord(SWord(60.0f * float(m.wsign) * (65536.0f / 360.0f))))); AC.VelPitch(FP(UWord(SWord(2.0f * (65536.0f / 360.0f))))); AC.SetRudder(0);
		me->SetManoeuvreTime(1000); return true; }
	if (m.bst && bdg_bunt_fly(me, m, b, o, vc, t, sk)) return true;
	if (o.R > 2500.0f && vc < 0.0f)		why = "out of his range: climb away";
	else if (o.aot > 100.0f && o.R > 1200.0f)	why = "he is ahead";
	else if (el > 8.0f && o.R > (bdg_sep_on() ? 1500.0f : 700.0f) && vc < 2.0f)	why = "he is not gaining: climb";
	else if (el > (vc < 0.0f ? 45.0f : 30.0f))
	{	if (bdg_sep_on() && o.R < 1200.0f && o.aot < 60.0f) { m.ext0 = t - 1.0f; if (bdg_gdef_tr()) fprintf(stderr, "[ext] t=%.2f id=%u v %u RENEW he is still astern R=%.0f\n", double(t), m.id, m.bandit, double(o.R)); }
		else why = "time"; }
	if (why && bdg_a8_on() && o.R > 1500.0f && o.aot < 100.0f) m.brk8 = t;
	if (why)
	{	if (bdg_gdef_tr()) fprintf(stderr, "[ext] t=%.2f id=%u v %u END +%.1f %s R=%.0f vc=%.0f v=%.0f agl=%.0f\n", double(t), m.id, m.bandit, double(el), why, double(o.R), double(vc), double(o.vm), double(o.agl));
		m.ext0 = 0.0f; m.setman = 0; m.last = t; me->ai.manoeuvre = MANOEUVRE_SELECT; me->ai.ManStep = PHASE0; return true; }
	if (bdg_bunt_fly(me, m, b, o, vc, t, sk)) return true;
	ACMMODEL& ACM = *me->fly.pAcmModel;
	ACM.Thrust(100);
	const bool a8p = bdg_a8_pilot(me), c6on = a8p && bdg_a7_env_c("BOB_A8_C6", 0.0f) != 0.0f;
	if (bdg_a7_weave() > 0.0f && t - m.seen > 3.0f && t - m.seen < 120.0f && t - m.hwck > (c6on ? 14.0f : 12.0f) - 6.0f * sk) m.hwck = t;
	const bool run8 = bdg_a8_run(me, m, t, o.R), gain8 = !run8 || (bdg_a8_pvc_ok(m, t) && m.pvc > 0.0f);
	const bool slow8 = bdg_a8_pilot(me) && float(me->vel_) * 1e-4f < bdg_a7_env_c("BOB_A8_HWV", 0.0f);
	const bool c6 = t >= m.hwck && t - m.hwck < (c6on ? 6.0f : 3.0f) && !(c6on && m.seen > m.hwck);
	const bool gainw = !slow8 && gain8 && t - m.seen < 4.0f + 4.0f * sk && m.seenR < bdg_a7_env_c("BOB_A7_HWR", 900.0f);
	const bool hw = bdg_a7_weave() > 0.0f && (gainw || (c6 && !(slow8 && !c6on)));
	const bool straight = !hw && bdg_a7_weave() > 0.0f && bdg_a7_env_c("BOB_A7_STRAIGHT", 0.0f) != 0.0f && t - m.seen < 6.0f + 6.0f * sk;
	if (hw != (m.hw != 0)) { m.hw = hw ? 1 : 0; if (bdg_gdef_tr()) fprintf(stderr, "[ext] t=%.2f id=%u v %u WEAVE %s seen %.1f s ago at %.0f m R=%.0f v=%.0f agl=%.0f\n", double(t), m.id, m.bandit, hw ? "hard" : "soft", double(t - m.seen), double(m.seenR), double(o.R), double(o.vm), double(o.agl)); }
	if ((!(c6on && c6 && !gainw) && t - m.wt >= (hw ? 2.5f + 1.0f * (1.0f - sk) : 2.0f + 2.0f * (1.0f - sk))) || (m.hwck == t && t - m.wt > 1.0f)) { m.wsign = -m.wsign; m.wt = t; }
	const float bank = straight ? 0.0f : (hw ? bdg_a7_weave() : 20.0f + 20.0f * sk) * float(m.wsign);
	float pd = o.agl > 2500.0f ? -10.0f : o.agl > 1500.0f ? -3.0f : o.agl > 800.0f ? 0.0f : o.agl > 400.0f ? 3.0f : 6.0f;
	if (bdg_sep_on()) pd = o.agl > 2500.0f ? -10.0f : o.agl > 1500.0f ? -5.0f : o.agl > 1200.0f ? -2.0f : o.agl > 800.0f ? 0.0f : o.agl > 400.0f ? 3.0f : 6.0f;
	if (me->vel_ < me->classtype->minvel * 2 && o.agl > (bdg_a6_on() ? 1500.0f : 600.0f) && pd > -8.0f) pd = -8.0f;
	else if (bdg_a6_on() && me->vel_ < me->classtype->minvel * 2 && pd > 0.0f) pd = 0.0f;
	if (run8 && bdg_a7_env_c("BOB_A8_CLIMB", 0.0f) != 0.0f && o.agl < 1500.0f && o.R > 1000.0f && bdg_a8_pvc_ok(m, t) && m.pvc <= 0.0f && me->vel_ >= me->classtype->minvel * 2 && pd < 4.0f) pd = 4.0f;
	me->SetManoeuvreTime(1000);
	if (bdg_a6_on()) { ACM.SetRudder(0); bdg_path_hold(me, m, pd, bank, t, -1.0f); return true; }
	ACM.FastRoll(FP(UWord(SWord(bank * (65536.0f / 360.0f)))));
	ACM.VelPitch(FP(UWord(SWord(pd * (65536.0f / 360.0f)))));
	ACM.SetRudder(0);
	return true;
}
static bool bdg_a7_home() { static int on = -1; if (on < 0) on = bdg_a7_env("BOB_A7_HOME", 1.0f) != 0.0f ? 1 : 0; return on != 0 && bdg_a7_on() && bdg_ext_on(); }
void bdg_a7_home_guard(MobileItemPtr list)
{
	static long tnext = 0, tt = 0;
	if (!bdg_a7_home() || (tt += Timer_Code.FRAMETIME) < tnext) return;
	tnext = tt + 25;
	const float t = float(mobileitem::timeofday) * 0.01f;
	for (AirStrucPtr ac = AirStrucPtr(list); ac; ac = AirStrucPtr(ac->nextmobile))
	{
		if (ac->Status.size != AIRSTRUCSIZE || ac->Status.deaded || ac->Status.deadtime || ac == Persons2::PlayerSeenAC || ac == Persons2::PlayerGhostAC) continue;
		if (!ac->classtype || !ac->fly.pModel || !ac->fly.pAcmModel || (ac->movecode == AUTO_COMBAT && ac->ai.unfriendly)) continue;
		const int v = int(ac->classtype->visible); if (v != ME109 && v != ME110) continue;
		BdgGdef& m = s_bdg_gdef[((ac->uniqueID.count * 2654435761u) >> 9) & 1023];
		if (m.id != ac->uniqueID.count) continue;
		AirStrucPtr b = (ac->ai.attacker && ac->ai.attacker->Status.size == AIRSTRUCSIZE) ? AirStrucPtr(ac->ai.attacker) : AirStrucPtr(0);
		if (!b || b->uniqueID.count != m.bandit || !bdg_gdef_applies(ac, b)) continue;
		const float dx = float(b->World.X - ac->World.X) * 0.01f, dy = float(b->World.Y - ac->World.Y) * 0.01f, dz = float(b->World.Z - ac->World.Z) * 0.01f;
		const float R = sqrtf(dx * dx + dy * dy + dz * dz);
		const bool near = R <= 1500.0f && dx * float(ac->vel_x) + dy * float(ac->vel_y) + dz * float(ac->vel_z) < 0.0f;
		if (R < 3000.0f && bob_ai_los(ac, b, NULL, NULL) == 0) { m.seen = t; m.seenR = R; }
		const float sk = float(ac->ai.combatskill) / 255.0f;
		if (float(ac->World.Y - Land_Scape.GetGroundLevel(ac)) * 0.01f < 150.0f) continue;
		const bool clr = t - m.seen > 10.0f + 15.0f * sk;
		if (!clr && !near) continue;
		if (clr && (t - m.seen > 120.0f || t - m.clrlast < 10.0f - 5.0f * sk)) continue;
		if (bdg_gdef_tr()) fprintf(stderr, "[ext] t=%.2f id=%u v %u HOME %s: movecode %d man %d R=%.0f seen %.1f s ago v=%.0f\n", double(t), m.id, m.bandit, clr ? "clearing turn" : "guard",
		                           int(ac->movecode), int(ac->ai.manoeuvre), double(R), double(t - m.seen), double(ac->vel_) * 1e-4);
		ac->SetUnfriendly(b); ac->information = IF_OUT_POS; ac->manoeuvretime = 0; ac->movecode = AUTO_COMBAT;
		if (b == Persons2::PlayerSeenAC || b == Persons2::PlayerGhostAC) ac->ai.simpleacm = FALSE;
		m.brk0 = m.jk0 = 0.0f; m.ext0 = 0.0f; m.clearing = clr ? 1 : 0; if (clr) m.clrlast = t; m.setman = MANOEUVRE_EXTENSION; m.last = t; bdg_gdef_set(ac, MANOEUVRE_EXTENSION);
	}
}
float bdg_break_since(AirStrucPtr me)
{
	static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_BREAK") ? 1 : 0;
	if (!tr || !me) return -1.0f;
	const BdgGdef& m = s_bdg_gdef[((me->uniqueID.count * 2654435761u) >> 9) & 1023];
	if (m.id != me->uniqueID.count || m.trig <= 0.0f) return -1.0f;
	return float(mobileitem::timeofday) * 0.01f - m.trig;
}
int bdg_guns_defence(AirStrucPtr me, AirStrucPtr agg)
{
	if (!bdg_gdef_applies(me, agg)) return -1;
	float R, bata, vc;
	if (!bdg_gdef_geom(me, agg, true, R, bata, vc)) return -1;
	BdgGdef& m = bdg_gdef(me, agg);
	const float t = float(mobileitem::timeofday) * 0.01f;
	m.seen = t;
	const int cur = int(me->ai.manoeuvre);
	int nm;
	if (bdg_mb_on() && cur == MANOEUVRE_LOWALT && !(bdg_ext_on() && me->vel_y >= 0))	nm = cur;
	else if (bdg_gdef_hard(cur))			{ nm = cur; if (bdg_mb_on() && cur == MANOEUVRE_BREAKTURN && m.brk0 <= 0.0f) { m.trig = m.brk0 = t; m.bside = 0; m.setman = cur; m.last = t; if (!m.step) m.step = 1; } }
	else if (bdg_gdef_dive(cur))	{ nm = (R < 600.0f && bata > 0.94f && t - m.last > 1.0f) ? MANOEUVRE_JINK : cur; if (nm != cur) { m.last = t; m.setman = nm; } }
	else if (cur == MANOEUVRE_EXTENSION && bdg_a8_run(me, m, t, R))	nm = cur;
	else							nm = bdg_gdef_pick(me, m, t, R, bata);
	if (bdg_gdef_tr()) fprintf(stderr, "[gdef] t=%.2f id=%u v %u SHOT skill=%d R=%.0f bata=%.0f vc=%.0f man=%d -> %d step=%d\n", double(t), m.id, m.bandit,
	                           int(me->ai.combatskill), double(R), double(acosf(fmaxf(-1.f, fminf(1.f, bata))) * 57.3f), double(vc), cur, nm, m.step);
	return nm;
}
bool bdg_gdef_holds(AirStrucPtr me)
{
	if (!bdg_gdef_on() || !me) return false;
	const BdgGdef& m = s_bdg_gdef[((me->uniqueID.count * 2654435761u) >> 9) & 1023];
	if (m.id != me->uniqueID.count || int(me->ai.manoeuvre) != m.setman || m.setman == 0) return false;
	const float t = float(mobileitem::timeofday) * 0.01f;
	if (bdg_ext_on() && m.setman == MANOEUVRE_EXTENSION && m.ext0 > 0.0f && t >= m.ext0 && t - m.ext0 < 45.0f) return true;
	return t >= m.last && t - m.last < (bdg_gdef_dive(m.setman) ? 10.0f : 4.0f);
}
bool bdg_gdef_frame(AirStrucPtr me)
{
	AirStrucPtr b = (me->ai.unfriendly && me->ai.unfriendly->Status.size == AIRSTRUCSIZE) ? AirStrucPtr(me->ai.unfriendly) : AirStrucPtr(0);
	{
		static int pur = -1; if (pur < 0) pur = getenv("BOB_AI_SEAT_PURSUE") && getenv("BOB_AI_PILOT") ? 1 : 0;
		if (pur && b && (me == Persons2::PlayerGhostAC || me == Persons2::PlayerSeenAC) && me->movecode == AUTO_COMBAT)
		{	const int c = int(me->ai.manoeuvre);
			if (c != MANOEUVRE_TURNINGFIGHT && c != MANOEUVRE_LOWALT && c != MANOEUVRE_COLLISIONAVOIDANCE && c != MANOEUVRE_SPINRECOVERY && c != MANOEUVRE_BAILOUT)
			{	me->ai.manoeuvre = MANOEUVRE_TURNINGFIGHT; me->ai.ManStep = PHASE0; me->SetManoeuvreTime(0); }
			return false; } }
	if (!bdg_gdef_applies(me, b) || me->movecode != AUTO_COMBAT) return false;
	BdgGdef& m = bdg_gdef(me, b);
	const float t = float(mobileitem::timeofday) * 0.01f;
	if (bdg_gdef_tr() && getenv("BOB_TRACE_GFR"))
	{	static float s_t[64]; float& lt = s_t[me->uniqueID.count & 63];
		if (t - lt >= 2.0f || t < lt) { lt = t; fprintf(stderr, "[gfr] t=%.2f id=%u man=%d step=%d setman=%d ext0=%.1f clr=%d seen=%.1f ago clrlast=%.1f ago R=%.0f\n", double(t), m.id, int(me->ai.manoeuvre),
		                int(me->ai.ManStep), m.setman, double(m.ext0 > 0.0f ? t - m.ext0 : -1.0f), m.clearing, double(t - m.seen), double(t - m.clrlast), double(me->Distance3D(&b->World)) * 0.01); } }
	if (bdg_mb_on() && m.setman == int(me->ai.manoeuvre) && (m.setman == MANOEUVRE_STEEPDIVE || m.setman == MANOEUVRE_EXTENSION || m.setman == MANOEUVRE_JINK || m.setman == MANOEUVRE_BREAKTURN))
	{
		const float vx = float(me->vel_x) * 1e-4f, vy = float(me->vel_y) * 1e-4f, vz = float(me->vel_z) * 1e-4f, v2 = vx * vx + vy * vy + vz * vz;
		if (vy < 0.0f && v2 > 1.0f)
		{	const float cg = sqrtf(vx * vx + vz * vz) / sqrtf(v2), need = v2 / (9.81f * 3.0f) * (1.0f - cg) - vy * 1.5f + 250.0f;
			const float agl = float(me->World.Y - Land_Scape.GetGroundLevel(me)) * 0.01f;
				if (bdg_ext_on() && m.setman == MANOEUVRE_STEEPDIVE && agl >= need && agl < need + 900.0f)
				{	if (bdg_gdef_tr()) fprintf(stderr, "[ext] t=%.2f id=%u dive levelled into the extension agl=%.0f need=%.0f v=%.0f\n", double(t), m.id, double(agl), double(need), double(sqrtf(v2)));
					m.brk0 = m.jk0 = 0.0f; m.ext0 = 0.0f; m.clearing = 0; m.setman = MANOEUVRE_EXTENSION; m.last = t; bdg_gdef_set(me, MANOEUVRE_EXTENSION); return true; }
			if (agl < need)
			{	if (bdg_gdef_tr()) fprintf(stderr, "[mbrk] t=%.2f id=%u PULL-OUT man %d agl=%.0f need=%.0f v=%.0f vz=%.0f\n", double(t), m.id, int(me->ai.manoeuvre), double(agl), double(need), double(sqrtf(v2)), double(vy));
				m.brk0 = m.jk0 = 0.0f; m.setman = MANOEUVRE_LOWALT; m.last = t; bdg_gdef_set(me, MANOEUVRE_LOWALT); return true; } } }
	if (bdg_a8_pilot(me) && m.brk8 > 0.0f && t >= m.brk8 && t - m.brk8 < bdg_a7_env_c("BOB_A8_UPT", 0.0f))
	{	const int c = int(me->ai.manoeuvre); const float agl = float(me->World.Y - Land_Scape.GetGroundLevel(me)) * 0.01f;
		if ((bdg_gdef_dive(c) || c == MANOEUVRE_DIVEANDZOOM) && m.setman != c && agl < 2500.0f && agl > 300.0f)
		{	if (bdg_gdef_tr()) fprintf(stderr, "[a8] t=%.2f id=%u v %u UP: Rowan %d -> climb, contact broken %.1f s ago agl=%.0f v=%.0f\n", double(t), m.id, m.bandit, c, double(t - m.brk8), double(agl), double(me->vel_) * 1e-4);
			m.brk0 = m.jk0 = 0.0f; m.setman = 0; me->ai.manoeuvre = MANOEUVRE_GAINHEIGHT; me->ai.ManStep = PHASE0; me->SetManoeuvreTime(1000); return true; } }
	if (bdg_ext_on() && bdg_gdef_dive(int(me->ai.manoeuvre)) && m.setman != int(me->ai.manoeuvre) && me->vel_y < 0)
	{	const float vx = float(me->vel_x) * 1e-4f, vy = float(me->vel_y) * 1e-4f, vz = float(me->vel_z) * 1e-4f, v2 = vx * vx + vy * vy + vz * vz;
		const float cg = sqrtf(vx * vx + vz * vz) / sqrtf(v2 + 1e-3f), need = v2 / (9.81f * 3.0f) * (1.0f - cg) - vy * 1.5f + 250.0f;
		const float agl = float(me->World.Y - Land_Scape.GetGroundLevel(me)) * 0.01f;
		if (agl >= need && agl < need + 900.0f)
		{	if (bdg_gdef_tr()) fprintf(stderr, "[ext] t=%.2f id=%u Rowan dive %d levelled into the extension agl=%.0f need=%.0f v=%.0f\n", double(t), m.id, int(me->ai.manoeuvre), double(agl), double(need), double(sqrtf(v2)));
			m.brk0 = m.jk0 = 0.0f; m.ext0 = 0.0f; m.clearing = 0; m.setman = MANOEUVRE_EXTENSION; m.last = t; bdg_gdef_set(me, MANOEUVRE_EXTENSION); return true; } }
	if (bdg_mb_on() && m.brk0 > 0.0f && t >= m.brk0 && t - m.brk0 < 5.0f && int(me->ai.manoeuvre) != MANOEUVRE_BREAKTURN)
	{	const int c = int(me->ai.manoeuvre);
		if (c == MANOEUVRE_LOWALT || c == MANOEUVRE_COLLISIONAVOIDANCE || c == MANOEUVRE_SPINRECOVERY || c == MANOEUVRE_BAILOUT) { if (bdg_gdef_tr()) fprintf(stderr, "[mbrk] t=%.2f id=%u emergency %d ends the break\n", double(t), m.id, c); m.brk0 = 0.0f; }
		else { if (bdg_gdef_tr()) fprintf(stderr, "[mbrk] t=%.2f id=%u man %d overrode the break at +%.2f: restored\n", double(t), m.id, c, double(t - m.brk0));
		       me->ai.manoeuvre = MANOEUVRE_BREAKTURN; me->ai.ManStep = PHASE1; m.setman = MANOEUVRE_BREAKTURN; return true; } }
	if (bdg_mb_on() && m.jk0 > 0.0f && t >= m.jk0 && t - m.jk0 < 3.0f && int(me->ai.manoeuvre) != MANOEUVRE_JINK)
	{	const int c = int(me->ai.manoeuvre);
		if (c == MANOEUVRE_LOWALT || c == MANOEUVRE_COLLISIONAVOIDANCE || c == MANOEUVRE_SPINRECOVERY || c == MANOEUVRE_BAILOUT || m.setman != MANOEUVRE_JINK) m.jk0 = 0.0f;
		else { if (bdg_gdef_tr()) fprintf(stderr, "[mbrk] t=%.2f id=%u man %d overrode the jink: restored\n", double(t), m.id, c);
		       me->ai.manoeuvre = MANOEUVRE_JINK; me->ai.ManStep = PHASE1; return true; } }
	if (t - m.chk < 0.25f && t >= m.chk) return false;
	m.chk = t;
	const float sk = float(me->ai.combatskill) / 255.0f;
	const float mem = 2.0f + 4.0f * sk, delay = 0.2f + 1.5f * (1.0f - sk);
	float R, bata, vc;
	bool geom = bdg_gdef_geom(me, b, false, R, bata, vc);
	const int cur0 = int(me->ai.manoeuvre);
	const bool waste = cur0 == MANOEUVRE_STALLTURN || cur0 == MANOEUVRE_LAZYTURN || cur0 == MANOEUVRE_GAINSPEED || cur0 == MANOEUVRE_CLIMBTURN;
	if (!geom && waste && R < 1500.0f && vc > 0.0f)
	{	const float dx = float(b->World.X - me->World.X), dy = float(b->World.Y - me->World.Y), dz = float(b->World.Z - me->World.Z);
		geom = (dx * me->vel_x + dy * me->vel_y + dz * me->vel_z) < 0.0f; }
	if (R < 3000.0f && bob_ai_los(me, b, NULL, NULL) == 0) { m.seen = t; m.seenR = R; bdg_a8_sample(m, t, R); }
	const bool know = t - m.seen <= mem;
	if (int(me->ai.manoeuvre) != MANOEUVRE_EXTENSION) { m.ext0 = 0.0f; m.clearing = 0; m.bst = 0; m.xon = 0; }
	if (!(geom && know) && bdg_ext_guard(me, b, m, t, sk, R, vc)) { m.since = -1e9f; return true; }
	if (!(geom && know) && bdg_ext_clear(me, m, t, sk)) { m.since = -1e9f; return true; }
	if (!geom || !know) { m.since = -1e9f; return false; }
	if (m.since < -1e8f) m.since = t;
	if (t - m.since < delay) return false;
	const int cur = int(me->ai.manoeuvre);
	if (bdg_gdef_hard(cur) || bdg_gdef_dive(cur) || cur == MANOEUVRE_SELECT || (bdg_mb_on() && cur == MANOEUVRE_LOWALT)) return false;
	if (bdg_ext_on() && cur == MANOEUVRE_EXTENSION && m.setman == MANOEUVRE_EXTENSION && m.ext0 > 0.0f && !m.clearing)
	{	if (bdg_a8_run(me, m, t, R)) return false;
		if (!(R < 600.0f && bata > 0.966f && t - m.ext0 > 2.0f)) return false;
		m.step = 0; m.ext0 = 0.0f; }
	const int nm = bdg_gdef_pick(me, m, t, R, bata);
	if (bdg_gdef_tr()) fprintf(stderr, "[gdef] t=%.2f id=%u v %u SEES skill=%d R=%.0f bata=%.0f vc=%.0f after %.2f s man=%d -> %d step=%d\n", double(t), m.id, m.bandit,
	                           int(me->ai.combatskill), double(R), double(acosf(fmaxf(-1.f, fminf(1.f, bata))) * 57.3f), double(vc), double(t - m.since), cur, nm, m.step);
	bdg_gdef_set(me, nm);
	return true;
}
bool bdg_gdef_flying(AirStrucPtr me)
{
	static const int on = (getenv("BOB_FAI_GDEF") && !strcmp(getenv("BOB_FAI_GDEF"), "1")) ? 1 : 0; if (!on) return false;
	AirStrucPtr b = (me->ai.unfriendly && me->ai.unfriendly->Status.size == AIRSTRUCSIZE) ? AirStrucPtr(me->ai.unfriendly) : AirStrucPtr(0);
	if (!b || me->movecode != AUTO_COMBAT || !bdg_gdef_applies(me, b)) return false;
	const BdgGdef& m = bdg_gdef(me, b);
	return m.setman != 0 && m.setman == int(me->ai.manoeuvre);
}
extern "C" void bob_acmi_event(unsigned long id, const char* type, const char* text);
static AirStrucPtr bdg_bfm_bandit(AirStrucPtr me) { return (me->ai.unfriendly && me->ai.unfriendly->Status.size == AIRSTRUCSIZE) ? AirStrucPtr(me->ai.unfriendly) : AirStrucPtr(0); }
enum { SZ_NONE, SZ_1V1, SZ_2V1, SZ_1V2, SZ_2V2, SZ_FEWVMANY, SZ_MANYVFEW, SZ_DIVISION };
enum { SEC_ALONE, SEC_WELDED, SEC_LOOSE, SEC_SANDWICH, SEC_BRACKET, SEC_SPLIT };
enum { PO_NONE, PO_ANGLES, PO_ENERGY, PO_DEFENSIVE, PO_EXTEND };
enum { RO_NONE, RO_ENGAGED, RO_FREE };
enum { EN_NONE, EN_ADV, EN_PAR, EN_DIS };
enum { PS_NONE, PS_OFF, PS_NEU, PS_DEF };
static const char* const s_bfm_size[] = { "none", "1v1", "2v1", "1v2", "2v2", "few-v-many", "many-v-few", "division" };
static const char* const s_bfm_sec[] = { "alone", "welded-wing", "loose-deuce", "sandwich", "bracket", "split" };
static const char* const s_bfm_post[] = { "-", "angles", "energy", "defensive", "extend" };
static const char* const s_bfm_role[] = { "-", "engaged", "free" };
static const char* const s_bfm_en[] = { "-", "advantage", "parity", "disadvantage" };
static const char* const s_bfm_pos[] = { "-", "offensive", "neutral", "defensive" };
enum { PL_NONE, PL_1V1, PL_PRESS, PL_SWITCH, PL_FREEATTACK, PL_BRACKET, PL_SEPARATE, PL_REGAIN, PL_SINGLETON, PL_TWOVONE };
static const char* const s_bfm_plan[] = { "-", "1v1", "press", "switch", "free-attack", "bracket", "separate", "regain", "singleton", "two-v-one" };
enum { ES_NONE, ES_ALONE, ES_WELDED, ES_MUTUAL, ES_SEPARATED };
enum { EP_NONE, EP_OFF, EP_ENERGY, EP_ANGLES, EP_EXTEND, EP_NEUTRAL };
static const char* const s_bfm_esec[] = { "-", "alone", "welded", "mutual-support", "separated" };
static const char* const s_bfm_epost[] = { "-", "offensive", "energy", "angles", "extending", "neutral" };
struct BdgBfmRec { unsigned char mine, theirs, size, dissimilar, section, post[2], role[2], energy, pos, esec, epost, plan; };
static bool operator==(const BdgBfmRec& a, const BdgBfmRec& b) { return !memcmp(&a, &b, sizeof a); }
struct BdgBfm { unsigned id; float next; BdgBfmRec rec, cand; unsigned bid; float bt, brange, bv[3];  float steer_at;};
static BdgBfm s_bdg_bfm[1024];
static float s_bfm_t;
static unsigned s_bfm_owner, s_bfm_orphan;
static bool bdg_bfm_on() { static int on = -1; if (on < 0) on = getenv("BOB_NO_BFM") ? 0 : 1; return on != 0; }
static bool bdg_bfm_live(AirStrucPtr a)
{
	return a && a->Status.size == AIRSTRUCSIZE && !a->Status.deaded && a->movecode != AUTO_SPIRAL2GROUND
	    && a->movecode != AUTO_DEATHSEQUENCE && a->movecode != AUTO_CRASHSKID && a->movecode != AUTO_CRASHROLL;
}
static float bdg_bfm_rng(AirStrucPtr a, AirStrucPtr b)
{
	const float dx = float(a->World.X - b->World.X), dy = float(a->World.Y - b->World.Y), dz = float(a->World.Z - b->World.Z);
	return sqrtf(dx * dx + dy * dy + dz * dz) * 0.01f;
}
static float bdg_bfm_es(AirStrucPtr a)
{
	const float vx = float(a->vel_x) * 0.0001f, vy = float(a->vel_y) * 0.0001f, vz = float(a->vel_z) * 0.0001f;
	return float(a->World.Y) * 0.01f + (vx * vx + vy * vy + vz * vz) / (2.0f * 9.80665f);
}
static bool bdg_bfm_on_tail(AirStrucPtr att, AirStrucPtr vic)
{
	const float dx = float(vic->World.X - att->World.X), dy = float(vic->World.Y - att->World.Y), dz = float(vic->World.Z - att->World.Z);
	const float r = sqrtf(dx * dx + dy * dy + dz * dz); if (r > 150000.0f || r < 1.0f) return false;
	const float av = sqrtf(float(att->vel_x) * att->vel_x + float(att->vel_y) * att->vel_y + float(att->vel_z) * att->vel_z) + 1.0f;
	const float vv = sqrtf(float(vic->vel_x) * vic->vel_x + float(vic->vel_y) * vic->vel_y + float(vic->vel_z) * vic->vel_z) + 1.0f;
	return (dx * att->vel_x + dy * att->vel_y + dz * att->vel_z) / (r * av) > 0.766f && (dx * vic->vel_x + dy * vic->vel_y + dz * vic->vel_z) / (r * vv) > 0.342f;
}
static AirStrucPtr bdg_bfm_engaged(AirStrucPtr m) { return (bdg_bfm_live(m) && m->movecode == AUTO_COMBAT) ? bdg_bfm_bandit(m) : AirStrucPtr(0); }
static int bdg_bfm_post(AirStrucPtr m)
{
	AirStrucPtr b = bdg_bfm_engaged(m); if (!b) return PO_NONE;
	if (bdg_bfm_on_tail(b, m)) return PO_DEFENSIVE;
	switch (int(m->ai.manoeuvre)) {
	case MANOEUVRE_EXTENSION: case MANOEUVRE_DIVEFORHOME: case MANOEUVRE_GOHOME: case MANOEUVRE_MOVEAWAY:
	case MANOEUVRE_CLIMBFORHOME: case MANOEUVRE_MAKEFORFRIENDLY: case MANOEUVRE_STRAIGHTDIVE: return PO_EXTEND;
	case MANOEUVRE_DIVEANDZOOM: case MANOEUVRE_ZOOM: case MANOEUVRE_ZOOMANDDROP:
	case MANOEUVRE_GAINHEIGHT: case MANOEUVRE_INTERCEPTHIGH: return PO_ENERGY;
	}
	return (bdg_bfm_es(m) > bdg_bfm_es(b) + 500.0f && m->World.Y > b->World.Y) ? PO_ENERGY : PO_ANGLES;
}
static int bdg_bfm_section(AirStrucPtr L, AirStrucPtr W, AirStrucPtr bL, AirStrucPtr bW)
{
	const bool wl = W && bdg_bfm_live(W);
	if (!wl) return SEC_ALONE;
	const bool welded = W->ai.manoeuvre == MANOEUVRE_WELDEDWINGMAN;
	const float d = bdg_bfm_rng(L, W);
	if (bL && bW) {
		if (welded || (bL == bW && d < 600.0f)) return SEC_WELDED;
		if ((bdg_bfm_on_tail(bW, L) && !bdg_bfm_on_tail(bW, W)) || (bdg_bfm_on_tail(bL, W) && !bdg_bfm_on_tail(bL, L))) return SEC_SANDWICH;
		if (bL == bW) return SEC_BRACKET;
		return (d > 3000.0f) ? SEC_SPLIT : SEC_LOOSE;
	}
	if (welded) return SEC_WELDED;
	return (d < 3000.0f) ? SEC_LOOSE : SEC_SPLIT;
}
static BdgBfmRec bdg_bfm_assess(AirStrucPtr L, AirStrucPtr W, BdgBfm& s)
{
	BdgBfmRec r; memset(&r, 0, sizeof r);
	AirStrucPtr bL = bdg_bfm_engaged(L), bW = bdg_bfm_engaged(W);
	if (!bL && !bW) return r;
	AirStrucPtr me = bL ? L : W, b = bL ? bL : bW;
	int mine = 0, theirs = 0;
	for (MobileItemPtr e = mobileitem::GetACList(); e; e = e->nextmobile) {
		AirStrucPtr ac = (AirStrucPtr)e;
		if (!bdg_bfm_live(ac) || bdg_bfm_rng(L, ac) > 5000.0f) continue;
		if (ac->nationality == L->nationality) { if (ac->movecode == AUTO_COMBAT) mine++; }
		else theirs++;
	}
	if (mine < 1) mine = 1; if (theirs < 1) theirs = 1;
	r.mine = (unsigned char)(mine > 255 ? 255 : mine); r.theirs = (unsigned char)(theirs > 255 ? 255 : theirs);
	r.size = (mine == 1 && theirs == 1) ? SZ_1V1 : (mine == 2 && theirs == 1) ? SZ_2V1 : (mine == 1 && theirs == 2) ? SZ_1V2
	       : (mine == 2 && theirs == 2) ? SZ_2V2 : (mine <= 2 && theirs >= 3) ? SZ_FEWVMANY : (mine >= 3 && theirs <= 2) ? SZ_MANYVFEW
	       : SZ_DIVISION;
	r.dissimilar = (me->classtype != b->classtype) ? 1 : 0;
	{
		float dmin = 5000.0f;
		for (MobileItemPtr e = mobileitem::GetACList(); e; e = e->nextmobile) {
			AirStrucPtr ac = (AirStrucPtr)e;
			if (ac != b && bdg_bfm_live(ac) && ac->nationality == b->nationality) { const float d = bdg_bfm_rng(b, ac); if (d < dmin) dmin = d; }
		}
		r.esec = (dmin < 1000.0f) ? ES_WELDED : (dmin < 3000.0f) ? ES_MUTUAL : (dmin < 5000.0f) ? ES_SEPARATED : ES_ALONE;
		const float vx = float(b->vel_x), vy = float(b->vel_y), vz = float(b->vel_z), vm = sqrtf(vx * vx + vy * vy + vz * vz) + 1.0f;
		const float bv[3] = { vx / vm, vy / vm, vz / vm }, rng = bdg_bfm_rng(me, b);
		float turn = 0.0f;
		if (s.bid == b->uniqueID.count && s_bfm_t - s.bt > 0.5f && s_bfm_t - s.bt < 5.0f) {
			float c = bv[0] * s.bv[0] + bv[1] * s.bv[1] + bv[2] * s.bv[2]; c = c > 1.0f ? 1.0f : c < -1.0f ? -1.0f : c;
			turn = acosf(c) * 57.29578f / (s_bfm_t - s.bt);
		}
		const float ax = float(b->World.X - me->World.X), ay = float(b->World.Y - me->World.Y), az = float(b->World.Z - me->World.Z);
		const float am = sqrtf(ax * ax + ay * ay + az * az) + 1.0f;
		const bool opening = s.bid == b->uniqueID.count && rng > s.brange + 100.0f && (bv[0] * ax + bv[1] * ay + bv[2] * az) / am > 0.5f;
		r.epost = bdg_bfm_on_tail(b, me) ? EP_OFF : (fabsf(bv[1]) > 0.342f) ? (opening ? EP_EXTEND : EP_ENERGY) : (turn > 6.0f) ? EP_ANGLES
		        : opening ? EP_EXTEND : EP_NEUTRAL;
		static int pr = -1; if (pr < 0) { const char* t = getenv("BOB_TRACE_BFM"); pr = (t && atoi(t) >= 2) ? 1 : 0; }
		if (pr && turn > 0.0f)
			fprintf(stderr, "[bfmp] t=%.0f bandit=%u man%d turn=%.1f climb=%.2f open=%d tail=%d\n", double(s_bfm_t),
			        unsigned(b->uniqueID.count), int(b->ai.manoeuvre), double(turn), double(bv[1]), opening ? 1 : 0, bdg_bfm_on_tail(b, me) ? 1 : 0);
		s.bid = b->uniqueID.count; s.bt = s_bfm_t; s.brange = rng; s.bv[0] = bv[0]; s.bv[1] = bv[1]; s.bv[2] = bv[2];
	}
	r.section = (unsigned char)bdg_bfm_section(L, W, bL, bW);
	r.post[0] = (unsigned char)bdg_bfm_post(L); r.role[0] = bL ? RO_ENGAGED : (L && bdg_bfm_live(L)) ? RO_FREE : RO_NONE;
	r.post[1] = W ? (unsigned char)bdg_bfm_post(W) : PO_NONE; r.role[1] = bW ? RO_ENGAGED : (W && bdg_bfm_live(W)) ? RO_FREE : RO_NONE;
	const float de = bdg_bfm_es(me) - bdg_bfm_es(b);
	r.energy = (de > 500.0f) ? EN_ADV : (de < -500.0f) ? EN_DIS : EN_PAR;
	r.pos = bdg_bfm_on_tail(me, b) ? PS_OFF : bdg_bfm_on_tail(b, me) ? PS_DEF : PS_NEU;
	const bool pair = r.section != SEC_ALONE, near = pair && r.section != SEC_SPLIT;
	const bool def = r.post[0] == PO_DEFENSIVE || r.post[1] == PO_DEFENSIVE;
	if (r.mine < 2 && r.theirs >= 2) r.plan = PL_SINGLETON;
	else if (pair && !near) r.plan = (r.pos == PS_OFF || r.energy == EN_ADV) ? PL_SEPARATE : PL_REGAIN;
	else if (!pair || r.mine < 2) r.plan = (r.pos == PS_OFF) ? PL_PRESS : PL_1V1;
	else if (def) r.plan = PL_FREEATTACK;
	else if (r.section == SEC_WELDED && r.esec == ES_WELDED) r.plan = PL_1V1;
	else if (r.section != SEC_WELDED && (r.esec == ES_WELDED || r.esec == ES_ALONE || r.esec == ES_SEPARATED)) r.plan = PL_TWOVONE;
	else if (r.pos == PS_OFF && r.energy == EN_DIS) r.plan = PL_SWITCH;
	else if (r.theirs >= 2) r.plan = PL_BRACKET;
	else r.plan = PL_PRESS;
	return r;
}
static bool bdg_bfm_steer_on() { static int on = -1; if (on < 0) { const char* e = getenv("BOB_BFM_STEER"); on = e ? (atoi(e) != 0) : 0; } return on != 0; }
static bool bdg_bfm_side(AirStrucPtr a);
static void bdg_bfm_steer(AirStrucPtr L, AirStrucPtr W, const BdgBfmRec& r, float& steer_at)
{
	if (s_bfm_t - steer_at < 30.0f) return;
	if (!bdg_bfm_steer_on() || !W || W->Status.size != AIRSTRUCSIZE || (r.plan != PL_FREEATTACK && r.plan != PL_TWOVONE)) return;
	AirStrucPtr F, E;
	if (r.role[0] == RO_FREE && r.role[1] == RO_ENGAGED) { F = L; E = W; }
	else if (r.role[1] == RO_FREE && r.role[0] == RO_ENGAGED) { F = W; E = L; }
	else return;
	AirStrucPtr t = 0;
	if (r.plan == PL_TWOVONE) t = bdg_bfm_bandit(E);
	else {
		float dmin = 1e9f;
		for (AirStrucPtr ac = AirStrucPtr(mobileitem::GetACList()); ac; ac = AirStrucPtr(ac->nextmobile)) {
			if (ac->nationality != E->nationality && bdg_bfm_live(ac) && bdg_bfm_on_tail(ac, E)) { const float d = bdg_bfm_rng(ac, E); if (d < dmin) { dmin = d; t = ac; } }
		}
	}
	if (!t || !bdg_bfm_live(t) || bdg_bfm_bandit(F) == t || !bdg_bfm_side(F)) return;
	Art_Int.SetEngage(F, t, MANOEUVRE_SELECT, ANGLES_0Deg, ANGLES_0Deg, false);
	steer_at = s_bfm_t;
	static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_BFM") ? 1 : 0;
	if (tr) fprintf(stderr, "[bfms] t=%.0f %s: free %u -> bandit %u (engaged %u)\n", double(s_bfm_t), s_bfm_plan[r.plan],
	                unsigned(F->uniqueID.count), unsigned(t->uniqueID.count), unsigned(E->uniqueID.count));
}
static bool bdg_bfm_engine_on() { static int on = -1; if (on < 0) on = getenv("BOB_NO_BFM_ENGINE") ? 0 : 1; return on != 0; }
static bool bdg_bfm_side(AirStrucPtr a)
{
	static int nat = -2; if (nat == -2) nat = getenv("BOB_BFM_NAT") ? atoi(getenv("BOB_BFM_NAT")) : -1;
	return nat < 0 || int(a->nationality) == nat;
}
static int bdg_bfm_style(AirStrucPtr m, AirStrucPtr b)
{
	const int mt = m->fly.pModel->Type, bt = b->fly.pModel->Type;
	const bool mE = mt == AT_BF109 || mt == AT_BF110, bE = bt == AT_BF109 || bt == AT_BF110;
	const bool mA = mt == AT_SPITFIRE || mt == AT_HURRICANE, bA = bt == AT_SPITFIRE || bt == AT_HURRICANE;
	return (mE && bA) ? 1 : (mA && bE) ? -1 : 0;
}
int bdg_bfm_pick(AirStrucPtr m, AirStrucPtr b, bool shot)
{
	if (!bdg_bfm_on() || !bdg_bfm_engine_on() || !m || !b || m->ai.combatskill < SKILL_HERO || !bdg_bfm_live(m) || !bdg_bfm_live(b)
	    || !m->fly.pModel || !b->fly.pModel || b->classtype->aerobaticfactor == AEROBATIC_LOW || !bdg_bfm_side(m)) return -1;
	const float dx = float(b->World.X - m->World.X) * 0.01f, dy = float(b->World.Y - m->World.Y) * 0.01f, dz = float(b->World.Z - m->World.Z) * 0.01f;
	const float R = sqrtf(dx * dx + dy * dy + dz * dz) + 0.1f;
	const float mx = float(m->vel_x) * 1e-4f, my = float(m->vel_y) * 1e-4f, mz = float(m->vel_z) * 1e-4f;
	const float bx = float(b->vel_x) * 1e-4f, by = float(b->vel_y) * 1e-4f, bz = float(b->vel_z) * 1e-4f;
	const float vm = sqrtf(mx * mx + my * my + mz * mz) + 0.1f, vb = sqrtf(bx * bx + by * by + bz * bz) + 0.1f;
	const float ata = (dx * mx + dy * my + dz * mz) / (R * vm);
	const float bata = -(dx * bx + dy * by + dz * bz) / (R * vb);
	const float tail = (dx * bx + dy * by + dz * bz) / (R * vb);
	const float vc = ((mx - bx) * dx + (my - by) * dy + (mz - bz) * dz) / R;
	const float dE = bdg_bfm_es(m) - bdg_bfm_es(b);
	const int style0 = bdg_bfm_style(m, b), style = style0 ? style0 : (dE > 300.0f ? 1 : -1);
	const AirStrucPtr L = m->leader ? AirStrucPtr(m->leader) : m;
	const BdgBfm& s = s_bdg_bfm[((L->uniqueID.count * 2654435761u) >> 9) & 1023];
	const bool alone = s.id == L->uniqueID.count && s.rec.plan == PL_SINGLETON;
	const char* post; int man;
	if (bata > 0.866f && ata > 0.866f && R < 2000.0f && vc > 0.0f) {
		post = "head-on";
		man = (style > 0) ? MANOEUVRE_ZOOM : MANOEUVRE_TURNINGFIGHT;
	} else if (bata > 0.866f && ata < 0.0f && R < 1500.0f) {
		post = "defensive";
		if (R < 800.0f && bata > 0.94f)										man = (vm > 100.0f) ? MANOEUVRE_HIGBARRELROLL : MANOEUVRE_JINK;
		else if (style > 0 && R > 900.0f && vm >= vb && !shot)				man = MANOEUVRE_SPLITS;
		else																man = MANOEUVRE_BREAKTURN;
	} else if (ata > 0.5f && tail > 0.5f && R < 3000.0f) {
		post = "offensive";
		if (R < 400.0f && ata > 0.94f)										man = MANOEUVRE_TURNINGFIGHT;
		else if (alone)														man = MANOEUVRE_SLASHINGATTACK;
		else if (R < 800.0f && vc > 40.0f && tail < 0.87f)					man = MANOEUVRE_LAGPURSUIT;
		else if (style > 0 && dE >= 0.0f)									man = MANOEUVRE_DIVEANDZOOM;
		else																man = MANOEUVRE_TURNINGFIGHT;
	} else {
		post = "neutral";
		if (R < 400.0f && vc < 0.0f && ata > 0.0f)							man = (style > 0) ? MANOEUVRE_ZOOM : MANOEUVRE_REVERSETURN;
		else if (alone)														man = (dE > 300.0f) ? MANOEUVRE_DIVEANDZOOM : MANOEUVRE_EXTENSION;
		else if (style > 0)
		{
			if (dE >= 300.0f)												man = MANOEUVRE_DIVEANDZOOM;
			else if (vm > 1.5f * vb || (vm > 120.0f && R < 1500.0f))		man = MANOEUVRE_ZOOM;
			else															man = MANOEUVRE_GAINSPEED;
		}
		else																man = MANOEUVRE_TURNINGFIGHT;
	}
	static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_BFM") ? 1 : 0;
	if (tr) fprintf(stderr, "[bfmm] t=%.0f id=%u v %u %s%s%s R=%.0f ata=%.0f bata=%.0f tail=%.0f vc=%.0f dE=%.0f %s -> man%d\n", double(s_bfm_t),
	                unsigned(m->uniqueID.count), unsigned(b->uniqueID.count), post, alone ? " alone" : "", shot ? " shot" : "", double(R),
	                double(acosf(fmaxf(-1.f, fminf(1.f, ata))) * 57.3f), double(acosf(fmaxf(-1.f, fminf(1.f, bata))) * 57.3f),
	                double(acosf(fmaxf(-1.f, fminf(1.f, tail))) * 57.3f), double(vc), double(dE), style > 0 ? "energy" : "angles", man);
	return man;
}
static void bdg_bfm_tick(AirStrucPtr a, float dt)
{
	if (!bdg_bfm_on() || !bdg_bfm_live(a)) return;
	if (!s_bfm_owner || ++s_bfm_orphan > 400) { s_bfm_owner = a->uniqueID.count; s_bfm_orphan = 0; }
	if (a->uniqueID.count == s_bfm_owner) { s_bfm_t += dt; s_bfm_orphan = 0; }
	if (a->leader || a->ai.combatskill < SKILL_HERO) return;
	if (!getenv("BOB_AI_PILOT") && (a->InPlayersElement() || a->PlayerInFlight())) return;
	const unsigned id = a->uniqueID.count;
	BdgBfm& s = s_bdg_bfm[((id * 2654435761u) >> 9) & 1023];
	if (s.id != id) { s.id = id; s.next = 0; memset(&s.rec, 0, sizeof s.rec); s.cand = s.rec; s.steer_at = -1e9f; }
	if (s_bfm_t < s.next) return;
	s.next = s_bfm_t + 2.0f;
	AirStrucPtr W = a->Follower();
	const BdgBfmRec v = bdg_bfm_assess(a, (W && W->Status.size == AIRSTRUCSIZE) ? W : AirStrucPtr(0), s);
	const bool changed = !(v == s.rec) && v == s.cand;
	s.cand = v;
	if (changed) s.rec = v;
	bdg_bfm_steer(a, (W && W->Status.size == AIRSTRUCSIZE) ? W : AirStrucPtr(0), s.rec, s.steer_at);
	if (!changed) return;
	AirStrucPtr b = bdg_bfm_bandit(a); const bool w = W && W->Status.size == AIRSTRUCSIZE;
	char txt[320];
	snprintf(txt, sizeof txt, "BFM: %s (%dv%d)%s; %s; lead %s/%s man%d; wing %d %s/%s man%d; energy %s; %s; enemy %s/%s; plan %s",
	         s_bfm_size[v.size], int(v.mine), int(v.theirs), v.dissimilar ? " dissimilar" : "", s_bfm_sec[v.section],
	         s_bfm_role[v.role[0]], s_bfm_post[v.post[0]], int(a->ai.manoeuvre),
	         w ? int(W->uniqueID.count) : -1, s_bfm_role[v.role[1]], s_bfm_post[v.post[1]], w ? int(W->ai.manoeuvre) : -1,
	         s_bfm_en[v.energy], s_bfm_pos[v.pos], s_bfm_esec[v.esec], s_bfm_epost[v.epost], s_bfm_plan[v.plan]);
	bob_acmi_event(a->uniqueID.count, "Message", txt);
	static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_BFM") ? 1 : 0;
	if (tr)
		fprintf(stderr, "[bfm] t=%.0f unit=%u nat=%d %s; bandit=%d man%d range=%.0f\n", double(s_bfm_t), id, int(a->nationality), txt,
		        b ? int(b->uniqueID.count) : -1, b ? int(b->ai.manoeuvre) : -1, b ? double(bdg_bfm_rng(a, b)) : -1.0);
}

static void bdg_elem_trace(AirStrucPtr a, float dt)
{
	static int on = -1; if (on < 0) on = getenv("BOB_TRACE_ELEMENT") ? 1 : 0;
	if (!on || a->Status.size != AIRSTRUCSIZE) return;
	static float t = 0.0f, nxt[1024]; static unsigned owner = 0; static int orphan = 0;
	if (!owner || ++orphan > 400) { owner = a->uniqueID.count; orphan = 0; }
	if (a->uniqueID.count == owner) { t += dt; orphan = 0; }
	float& n = nxt[a->uniqueID.count & 1023];
	if (t < n) return;
	n = t + 5.0f;
	AirStrucPtr L = (AirStrucPtr)a->leader; AirStrucPtr u = a->ai.Unfriendly(); AirStrucPtr lu = L ? L->ai.Unfriendly() : AirStrucPtr(0);
	const int tk = int(a->ai.elementtactics);
	fprintf(stderr, "[elem] t=%.0f id=%u nat=%d shp=%d %s tact=%d(%s) man=%d mc=%d rngL=%.0f unf=%d Lunf=%d spd=%.0f alt=%.0f\n", double(t), a->uniqueID.count, int(a->nationality), int(a->classtype->visible),
	        L ? "WING" : "LEAD", tk, tk == WELDEDWING ? "WELDED" : tk == LOOSEDEUCE ? "LOOSE" : "other", int(a->ai.manoeuvre), int(a->movecode),
	        L ? double(bdg_bfm_rng(a, L)) : -1.0, u ? int(u->uniqueID.count) : -1, lu ? int(lu->uniqueID.count) : -1,
	        double(a->vel_) * 1e-4 * 3.6, double(a->World.Y) * 0.01);
}

void bdg_fatigue_tick(AirStrucPtr a, float g, int path)
{
	bdg_elem_trace(a, Timer_Code.FRAMETIME * 0.01f);
	bdg_bfm_tick(a, Timer_Code.FRAMETIME * 0.01f);
	if (!bdg_fatigue_on()) return;
	BdgPilot* p = bdg_pil(a, a->movecode == AUTO_COMBAT);
	if (!p) return;
	const float dt = Timer_Code.FRAMETIME * 0.01f, q = bdg_q300(a);
	const bool nw = path == 1 && bdg_gtol_new(); const float gin = g;
	if (g < 0 && !nw) {
		const float vx = float(a->vel_x) * 1e-4f, vy = float(a->vel_y) * 1e-4f, vz = float(a->vel_z) * 1e-4f;
		if (p->seen) {
			const float k = (dt < 0.5f) ? dt / 0.5f : 1.0f;
			float ax = (vx - p->vx) / dt, ay = (vy - p->vy) / dt + 9.80665f, az = (vz - p->vz) / dt;
			const float am = sqrtf(ax * ax + ay * ay + az * az);
			if (am > 98.0665f) { const float s = 98.0665f / am; ax *= s; ay *= s; az *= s; }
			p->sax += (ax - p->sax) * k; p->say += (ay - p->say) * k; p->saz += (az - p->saz) * k;
			g = sqrtf(p->sax * p->sax + p->say * p->say + p->saz * p->saz) / 9.80665f; if (g > 9.0f) g = 9.0f;
		} else g = 1.0f;
		p->vx = vx; p->vy = vy; p->vz = vz; p->seen = true;
	}
	float force = p->roll * bdg_roll_k(a) * q; if (force > 1.0f) force = 1.0f;
	if (path == 0) { const float lim = bdg_g_inst(a, *p); if (lim > 1.0f && g > lim) g = lim; }
	const float graw = g;
	if (nw) { const float gn = graw < 1.0f ? graw : 1.0f; p->ns += (gn - p->ns) * (dt < 2.5f ? dt / 2.5f : 1.0f); }
	p->gs += (g - p->gs) * (dt < 1.0f ? dt : 1.0f);
	p->gsus += (graw - p->gsus) * (dt < 5.0f ? dt / 5.0f : 1.0f);
	g = p->gs;
	float ge = (g - 2.5f) / 2.5f; if (ge < 0) ge = 0;
	float d = (ge * ge / 40.0f + force * 0.006f) * p->tiring;
	if (g < 2.0f && force < 0.3f) d -= 0.003f;
	static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_FATIGUE") ? 1 : 0;
	const float tol = bdg_g_tol(*p);
	if (p->rc > 0) p->rc -= dt;
	static int ptr_ = -1; if (ptr_ < 0) ptr_ = getenv("BOB_TRACE_PMA") ? 1 : 0;
	if (p->bo > 0) { if ((p->bo -= dt) <= 0) { if (tr) fprintf(stderr, "[fatigue] id=%u comes round\n", p->id); if (nw && !p->redo) p->rc = 10.0f; p->redo = false; if (nw && ptr_) { s_bdg_gtolN[2]++; fprintf(stderr, "[pma_gtol] id=%u ev=ROUND\n", p->id); } } }
	else if (path == 1 && p->gsus > tol + 0.7f && !bdg_emergency(a, p)) {
		p->bo = nw ? 8.0f + 6.0f * p->F : 3.0f + 3.0f * p->F;
		if (nw && ptr_) { s_bdg_gtolN[0]++; fprintf(stderr, "[pma_gtol] id=%u ev=BLACKOUT g=%.2f gsus=%.2f tol=%.2f F=%.2f bo=%.1f\n", p->id, gin, p->gsus, tol, p->F, p->bo); }
		if (tr) fprintf(stderr, "[fatigue] id=%u shape=%d BLACKOUT g=%.2f tol=%.2f skill=%d F=%.2f for %.1f s\n", p->id, int(a->classtype->visible), g, tol, int(a->ai.combatskill), p->F, p->bo);
	}
	else if (nw && p->ns < bdg_gneg_tol(*p) - 0.7f && !bdg_emergency(a, p)) {
		p->bo = 3.0f + 2.0f * p->F; p->redo = true;
		if (ptr_) { s_bdg_gtolN[1]++; fprintf(stderr, "[pma_gtol] id=%u ev=REDOUT g=%.2f ns=%.2f F=%.2f\n", p->id, gin, p->ns, p->F); }
	}
	if (path == 1 && !bdg_emergency(a, p)) {
		const float o1 = p->gsus - (bdg_g_lim(a, *p) - ((bdg_flying(a) < SKILL_REGULAR) ? 0.0f : 0.3f)), o2 = p->gs - bdg_g_inst(a, *p);
		const float over = (o1 > o2) ? o1 : o2;
		p->pull += (over > 0) ? -(1.0f + 2.0f * over) * dt : 1.0f * dt; if (p->pull < 0.1f) p->pull = 0.1f; if (p->pull > 1.0f) p->pull = 1.0f; }
	p->F += d * dt; if (p->F < 0) p->F = 0; if (p->F > 1) p->F = 1;
	if (tr && (p->tr += dt) >= 2.0f) {
		p->tr = 0;
		fprintf(stderr, "[fatigue] id=%u shape=%d path=%d mc=%d g=%.2f ias=%.0f roll=%.2f force=%.2f F=%.3f rollcap=%.2f gcap=%.2f glim=%.1f gsus=%.2f\n", p->id,
		        int(a->classtype->visible), path, int(a->movecode), g, 300.0 * sqrt(q), p->roll, force, p->F, bdg_roll_capacity(a), bdg_g_capacity(a), bdg_g_limit(a), p->gsus);
	}
	if (a->movecode == AUTO_COMBAT) bdg_tom_tick(a, p, dt, g);
	p->ohdg = SWord(a->hdg);
	p->roll = 0;
}
#endif
#if BOB_LINUX
static void bdg_fighterfix(MobileItemPtr entry)
{
	if (entry->Status.size != AirStrucSize || _DPlay.Implemented) return;
	static int on = -1;
	if (on < 0) { extern int rowan_bdg_int(const char*, int); on = rowan_bdg_int("BOB_FIGHTERFIX", 0); }
	if (!on) return;
	AirStrucPtr a = (AirStrucPtr)entry;
	if (a == Persons2::PlayerSeenAC || a == Persons2::PlayerGhostAC || a->Status.deadtime || a->weap.Ejected) return;
	const ShapeNum vis = a->classtype->visible;
	if (vis != SPIT && vis != HURR && vis != ME109 && vis != ME110) return;
	if (SHAPESTUFF.GetShapePtr(a->shape)->AnimDataSize != AIRCRAFTANIM) return;
	AircraftAnimData* ad = (AircraftAnimData*)a->Anim;
	static int testAt = -2; static time_t t0 = 0; static bool testDone = false;
	if (testAt == -2) { const char* e = getenv("BOB_TEST_FIGHTERDAMAGE_AT"); testAt = e ? atoi(e) : -1; }
	if (testAt >= 0 && !testDone && Persons2::PlayerSeenAC && a->nationality != Persons2::PlayerSeenAC->nationality) {
		if (!t0) t0 = time(0);
		if (time(0) - t0 >= testAt) { testDone = true; ad->ENGINELEFT = BS_DAMLV1;
			fprintf(stderr, "[fighterfix] test: engine of uid=0x%x damaged (alt %.0f m)\n", (unsigned)a->uniqueID.count, a->World.Y / 100.0); } }
	if (a->movecode != AUTO_COMBAT || !a->ai.unfriendly) return;
	const int L = ad->ENGINELEFT, R = ad->ENGINERIGHT;
	const bool hit = (vis == ME110) ? ((L + R) / 2.0 > 80.0 * 0.667) : (((L > R) ? L : R) > 80);
	if (!hit) return;
	static unsigned decided[256]; static int nd = 0;
	for (int q = 0; q < nd; q++) if (decided[q] == a->uniqueID.count) return;
	if (nd < 256) decided[nd++] = a->uniqueID.count;
	const bool bail = getenv("BOB_TEST_FIGHTERFIX_ALWAYS") || Math_Lib.rnd(3) == 0;
	if (getenv("BOB_TRACE_FIGHTERFIX"))
		fprintf(stderr, "[fighterfix] uid=0x%x shape %d engines %d/%d alt %.0f m: %s\n", (unsigned)a->uniqueID.count, (int)vis, L, R,
		        a->World.Y / 100.0, bail ? (a->World.Y >= FT_4000 ? "bails out" : "would bail, below 4000 ft") : "stays with it");
	if (bail && a->World.Y >= FT_4000)
	{
		a->ai.manoeuvre = MANOEUVRE_BAILOUT;
		a->ai.ManStep = PHASE0;
	}
}
#endif

void mobileitem::MoveList(MobileItemPtr entry,WorldStuff& world)
{
#if BOB_LINUX
	if (getenv("BOB_MANUAL") && entry == Persons2::PlayerSeenAC) {
		static int handed = 0;
		if (!handed) {
			handed = 1;
			fprintf(stderr, "[manual] movecode was %d -> AutoToggle(MANUAL)\n", (int)entry->movecode);
			fflush(stderr);
			Manual_Pilot.AutoToggle(ManualPilot::MANUAL);
		}
	}
#if BOB_LINUX
	if (entry == Persons2::PlayerSeenAC && !getenv("BOB_NO_BDG_AUTOPILOT")) {
		static time_t apAt = 0, apTrace = 0;
		if (Key_Tests.KeyPress3d((KeyVal3D)(286*2))) {
			Manual_Pilot.AutoToggle(ManualPilot::TOGGLE);
			apAt = time(0);
			if (getenv("BOB_TRACE_AUTOPILOT"))
				fprintf(stderr, "[autopilot] Ctrl+A: AutoToggle(TOGGLE), movecode now %d\n", (int)entry->movecode);
		}
		if (apAt && getenv("BOB_TRACE_AUTOPILOT") && time(0) - apTrace >= 5) {
			apTrace = time(0);
			fprintf(stderr, "[autopilot] +%lds movecode=%d alt=%.0f m vel=%d\n", (long)(apTrace - apAt),
			        (int)entry->movecode, entry->World.Y / 100.0, (int)entry->vel_);
		}
	}
#endif
#if BOB_LINUX
	if (entry == Persons2::PlayerSeenAC) {
		static int s_off = -1; if (s_off < 0) s_off = getenv("BOB_NO_DUEL_AWARE") ? 1 : 0;
		extern long bdg_simtime_cs;
		static time_t s_last = 0; static long s_t0 = 0; static bool s_done = false;
		time_t now = time(0);
		if (!s_last || now - s_last > 5) { s_t0 = bdg_simtime_cs; s_done = false; }
		s_last = now;
		if (!s_off && !s_done && bdg_simtime_cs - s_t0 >= 200) {
			s_done = true;
			struct DuelSpot : ArtInt { static bool Call(AirStruc* a, AirStruc* t) { return ((DuelSpot&)Art_Int).SpottedUnfriendly(a, t); }
			                           static AirStruc* Ac(int i) { return ACArray[i]; } static int N() { return ACARRAYSIZE; } };
			AirStrucPtr me = (AirStrucPtr)entry, foe = NULL; int nf = 0, ne = 0;
			for (int i = 0; i < DuelSpot::N(); i++) {
				AirStrucPtr a = DuelSpot::Ac(i);
				if (!a || a->Status.deadtime) continue;
				if (a->nationality == me->nationality) nf++; else { ne++; foe = a; }
			}
			bool fire = (nf == 1 && ne == 1 && foe && !foe->ai.unfriendly);
			if (fire) DuelSpot::Call(foe, me);
			if (foe && nf == 1 && ne == 1 && getenv("BOB_TEST_FOE_SKILL"))
				foe->ai.combatskill = (SkillType)atoi(getenv("BOB_TEST_FOE_SKILL"));
			if (getenv("BOB_TRACE_DUEL_AWARE"))
				fprintf(stderr, "[duelaware] friends=%d enemies=%d foe=0x%x -> %s\n", nf, ne, foe ? (unsigned)foe->uniqueID.count : 0u,
				        fire ? "enemy spots the player" : "no change");
		}
	}
#endif
#if BOB_LINUX
	if (entry == Persons2::PlayerSeenAC && (getenv("BOB_TEST_BANDITCALL_AT") || getenv("BOB_TEST_SPOTPLAYER_AT"))) {
		const char* atS = getenv("BOB_TEST_SPOTPLAYER_AT") ? getenv("BOB_TEST_SPOTPLAYER_AT") : getenv("BOB_TEST_BANDITCALL_AT");
		struct BdgSpot : ArtInt { static bool Call(AirStruc* a, AirStruc* t) { return ((BdgSpot&)Art_Int).SpottedUnfriendly(a, t); }
		                          static void Engage(AirStruc* a, AirStruc* t) { ((BdgSpot&)Art_Int).SetEngage(a, t, MANOEUVRE_SELECT, ANGLES_0Deg, ANGLES_0Deg, false); }
		                          static AirStruc* Ac(int i) { return ACArray[i]; } static int N() { return ACARRAYSIZE; } };
		static time_t t0 = 0; static bool done = false;
		if (!t0) t0 = time(0);
		if (!done && time(0) - t0 >= atoi(atS)) {
			done = true;
			AirStrucPtr me = (AirStrucPtr)entry, best = NULL; FP bd = 0;
			for (int i = 0; i < BdgSpot::N(); i++) {
				AirStrucPtr a = BdgSpot::Ac(i);
				if (!a || a->nationality == me->nationality) continue;
				FP d = me->Distance3DSquared(&a->World);
				if (!best || d < bd) { best = a; bd = d; }
			}
			fprintf(stderr, "[groundturn] test: player calls bandit uid=0x%x at %.0f m\n", best ? (unsigned)best->uniqueID.count : 0u,
			        best ? sqrt(double(bd)) / 100.0 : 0.0);
			if (best && getenv("BOB_TEST_SPOTPLAYER_AT")) { BdgSpot::Call(best, me); BdgSpot::Engage(me, best); }
			else if (best && !getenv("BOB_TEST_BANDITCALL_DRY")) BdgSpot::Call(me, best);
		}
		static time_t lastG = 0;
		if (done && getenv("BOB_TRACE_GROUNDTURN") && time(0) - lastG >= 5) {
			lastG = time(0);
			for (AirStrucPtr nf = ((AirStrucPtr)entry)->FindFormpos0(); nf; nf = nf->fly.nextflight)
				for (AirStrucPtr f = nf; f; f = f->Follower())
					fprintf(stderr, "[groundturn] +%lds uid=0x%x movecode=%d manoeuvre=%d gear=%d alt=%.0fm vel=%d\n",
					        (long)(lastG - t0), (unsigned)f->uniqueID.count, (int)f->movecode, (int)f->ai.manoeuvre,
					        f->fly.pModel ? (int)f->fly.pModel->GearTouched : -1, f->World.Y / 100.0, (int)f->vel_);
		}
	}
#endif
#if BOB_LINUX
	if (entry == Persons2::PlayerSeenAC && getenv("BOB_TEST_RAM_AT")) {
		struct BdgRam : ArtInt { static AirStruc* Ac(int i) { return ACArray[i]; } static int N() { return ACARRAYSIZE; } };
		static time_t t0 = 0; static bool done = false;
		if (!t0) t0 = time(0);
		AirStrucPtr me = (AirStrucPtr)entry;
		if (!done && time(0) - t0 >= atoi(getenv("BOB_TEST_RAM_AT")) && me->fly.pModel) {
			done = true;
			AirStrucPtr best = NULL; FP bd = 0;
			for (int i = 0; i < BdgRam::N(); i++) {
				AirStrucPtr a = BdgRam::Ac(i);
				if (!a || a == me || a->nationality != me->nationality) continue;
				FP d = me->Distance3DSquared(&a->World);
				if (!best || d < bd) { best = a; bd = d; }
			}
			if (best) {
				currworld->RemoveFromWorld(me);
				me->fly.pModel->ResetPosition(me, best->World.X, best->World.Y + 200, best->World.Z);
				currworld->AddToWorld(me);
				fprintf(stderr, "[friendcoll] test: player put 2 m above friendly uid=0x%x (was %.0f m away)\n",
				        (unsigned)best->uniqueID.count, sqrt(double(bd)) / 100.0);
			}
		}
	}
#endif
	if (entry == Persons2::PlayerSeenAC) bob_sortie_tick(AirStrucPtr(entry));
	if (getenv("BOB_AI_PILOT") && entry == Persons2::PlayerSeenAC) {
		static time_t t0 = 0, lastTrace = 0;
		static int handed = 0;
		{ static int gen = 0; if (gen != g_sortie_gen) { gen = g_sortie_gen; t0 = 0; handed = 0; lastTrace = 0; simt_reset_flag = 1; } }
		static double simt = 0; if (simt_reset_flag) { simt = 0; simt_reset_flag = 0; } simt += Timer_Code.FRAMETIME * 0.01;
		time_t now = (time_t)simt;
		if (!t0) t0 = now;
		if (!handed && now - t0 >= atoi(getenv("BOB_AI_PILOT"))) {
			handed = 1;
			fprintf(stderr, "[aipilot] movecode %d -> AutoToggle(TOGGLE) at +%lds\n", (int)entry->movecode, (long)(now - t0));
			fflush(stderr);
			Manual_Pilot.AutoToggle(ManualPilot::TOGGLE);
		}
		if (handed && (bob_fai_all() || !getenv("BOB_AI_SEAT_ROWAN_IDLE")) && Manual_Pilot.ControlledAC2 == entry) {
			if (entry->movecode == AUTO_COMBAT && AirStrucPtr(entry)->fly.pModel && AirStrucPtr(entry)->fly.pModel->Controlled)
			{	AirStrucPtr(entry)->fly.pModel->Controlled = FALSE;
				static bool s_said = false; if (!s_said) { s_said = true; fprintf(stderr, "[aipilot] seat model Controlled cleared for the combat AI\n"); } }
			static double nextLook = 0.0; if (nextLook > simt + 2.0) nextLook = 0.0;
			if (simt >= nextLook && entry->movecode != AUTO_COMBAT && entry->movecode != AUTO_PRECOMBAT && !(Persons2::PlayerGhostAC && Persons2::PlayerGhostAC->movecode == AUTO_COMBAT)) {
				nextLook = simt + 1.0;
				extern int bob_ai_los(AirStrucPtr, AirStrucPtr, float*, float*);
				AirStrucPtr best = NULL; double bd = 1e30;
				for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile) {
					AirStrucPtr o = AirStrucPtr(m);
					if (o == entry || o->Status.size != AIRSTRUCSIZE || o->nationality == entry->nationality || o->Status.deaded || o->Status.deadtime) continue;
					if (!o->classtype || o->classtype->aerobaticfactor == AEROBATIC_LOW) continue;
					const double dx = double(o->World.X - entry->World.X), dy = double(o->World.Y - entry->World.Y), dz = double(o->World.Z - entry->World.Z);
					const double d2 = dx * dx + dy * dy + dz * dz;
					if (d2 < bd && d2 < 1000000.0 * 1000000.0 && bob_ai_los(AirStrucPtr(entry), o, NULL, NULL) == 0) { bd = d2; best = o; }
				}
				if (best) {
					AirStrucPtr me_ = AirStrucPtr(entry);
					me_->SetUnfriendly(best); me_->information = IF_OUT_POS; me_->manoeuvretime = 0;
					me_->movecode = AUTO_COMBAT; me_->ai.manoeuvre = MANOEUVRE_SELECT;
					AirStrucPtr gh_ = Persons2::PlayerGhostAC;
					if (gh_ && gh_ != me_) { gh_->SetUnfriendly(best); gh_->information = IF_OUT_POS; gh_->manoeuvretime = 0; gh_->movecode = AUTO_COMBAT; gh_->ai.manoeuvre = MANOEUVRE_SELECT; }
					if (getenv("BOB_TRACE_FAIWHO")) fprintf(stderr, "[faiengage] handed seat id=%d engages id=%d at %.0f m t=%.1f\n", int(entry->uniqueID.count), int(best->uniqueID.count), sqrt(bd) * 0.01, simt);
				}
			}
		}
		static int lastMc = -1;
		if (now - lastTrace >= 1 || (int)entry->movecode != lastMc) {
			lastTrace = now; lastMc = (int)entry->movecode;
			SLong gl = Land_Scape.GetGroundLevel(entry);
			fprintf(stderr, "[aipilot] +%lds player movecode=%d handed=%d alt=%.2f m ground=%.2f m above=%.2f m\n",
					(long)(now - t0), (int)entry->movecode, handed, entry->World.Y / 100.0, gl / 100.0,
					(entry->World.Y - gl) / 100.0);
			fflush(stderr);
		}
	}
	if (getenv("BOB_TRACE_LOOP")) {
		static long calls = 0;
		if ((calls++ % 600) == 0)
			fprintf(stderr, "[loop] MoveList calls=%ld PlayerSeenAC=%p entry=%p isplayer=%d\n",
			        calls, (void*)Persons2::PlayerSeenAC, (void*)entry,
			        entry == Persons2::PlayerSeenAC), fflush(stderr);
		if (entry == Persons2::PlayerSeenAC) {
			static long pn = 0;
			if ((pn++ % 300) == 0)
				fprintf(stderr, "[loop] PLAYER entry seen %ld times, movecode=%d\n",
				        pn, (int)entry->movecode), fflush(stderr);
		}
	}
#endif
#ifdef _OLDWORLD
	static bool firstframe = true;
	if(firstframe)
	{
		for(MobileItemPtr mob = ACList; mob; mob = mob->nextmobile)
		{
			mob->OldWorld = mob->World;
			mob->OldSector = world.GetSector(mob);
		}
		for(mob = SAGList; mob; mob = mob->nextmobile)
		{
			mob->OldWorld = mob->World;
			mob->OldSector = world.GetSector(mob);
		}
		firstframe = false;
	}
#endif

	currworld=&world;

#ifdef DEBUGMOVE
	FILE* fp;
	if (_Replay.Record)
	{
		fp=fopen("record.txt","at");
	}
	else if (_Replay.Playback)
	{
		fp=fopen("playback.txt","at");
	}
	else if (_DPlay.Implemented)
	{
		fp=fopen("commsac.txt","at");
	}
#endif

#if BOB_LINUX
	static unsigned s_posTick = 0; static int s_posN = -1;
	if (s_posN < 0) { const char* e = getenv("BOB_TRACE_ACPOS"); s_posN = e ? atoi(e) : 0; }
	if (s_posN > 0) s_posTick++;
#endif
	while (entry)
	{
#if BOB_LINUX
		bdg_bomberfix(entry);
		bdg_fighterfix(entry);
		bdg_gunnerfix(entry);
		if (entry->Status.size == AirStrucSize && getenv("BOB_TRACE_DUEL")) {
			AirStrucPtr ac = AirStrucPtr(entry); static unsigned s_id[64]; static int s_st[64]; static time_t s_t0 = 0;
			if (!s_t0) s_t0 = time(0);
			int slot = ac->uniqueID.count & 63;
			int st = (ac->AircraftDamaged() ? 1 : 0) | ((ac->Status.deadtime || ac->Status.deaded) ? 2 : 0)
			       | ((ac->movecode == AUTO_NOPPILOT || ac->movecode == AUTOSAG_DESTROYED) ? 4 : 0);
			if (s_id[slot] != ac->uniqueID.count) { s_id[slot] = ac->uniqueID.count; s_st[slot] = 0; }
			if (st != s_st[slot]) {
				AirStrucPtr k = AirStrucPtr(ac->ai.attacker);
				fprintf(stderr, "[duel] +%lds id=%d type=%d state %d->%d (1 damaged, 2 dead, 4 no pilot/destroyed) alt=%d attacker=%d\n",
					long(time(0) - s_t0), int(ac->uniqueID.count), ac->fly.pModel ? int(ac->fly.pModel->Type) : -1, s_st[slot], st,
					int(ac->World.Y / 100), k ? int(k->uniqueID.count) : -1);
				s_st[slot] = st;
			}
		}
		if (s_posN > 0 && (s_posTick % s_posN) == 0 && entry->Status.size == AirStrucSize) {
			AirStrucPtr ac = AirStrucPtr(entry); AirStrucPtr u = AirStrucPtr(ac->ai.unfriendly);
			fprintf(stderr, "[acpos] t=%u id=%d nat=%d type=%d mc=%d man=%d pos=(%d,%d,%d) vel=%d unf=%d dead=%d\n", s_posTick,
				int(ac->uniqueID.count), int(ac->nationality), ac->fly.pModel ? int(ac->fly.pModel->Type) : -1, int(ac->movecode), int(ac->ai.manoeuvre),
				int(ac->World.X / 100), int(ac->World.Y / 100), int(ac->World.Z / 100), int(ac->vel_), u ? int(u->uniqueID.count) : -1, int(ac->Status.deaded));
		}
#endif
		ULong state=_Replay.GetState();

		if (_Replay.IsCampState(state))
		{

			if(!(timeofday & 0xff))
				if(entry->Status.size == AIRSTRUCSIZE)
					if(entry != Persons2::PlayerSeenAC)
						if(entry->movecode != AUTO_SPAREAC)
						{
							AirStrucPtr ac = AirStrucPtr(entry);
							MinAnimData* mad = (MinAnimData*)ac->Anim;
							if (	mad->IsInvisible
								||	(ac->fly.pModel->CrashTime >= DEADTIMEOUT_RECYCLE)	)
								ac->RecycleAC();
						}
		}

		MobileItemPtr	next=entry->nextmobile;
		UWord	oldsector=-1;
		if (entry->movecode!=AUTO_NOPPILOT)
			oldsector=	world.GetSector(*entry);

		assert (entry!=Persons2::PlayerGhostAC)
		if((entry == Persons2::PlayerSeenAC) && (Persons2::PlayerSeenAC->classtype->aerobaticfactor != AEROBATIC_LOW))
		{

#ifdef DEBUGMOVE
			if (_Replay.Record || _Replay.Playback || _DPlay.Implemented)
			{
				UWord uid=entry->uniqueID.count;
				fprintf(fp,"%d ID=%x X=%d Y=%d Z=%d H=%d P=%d R=%d V=%d (ghost)\n",
					_Replay.replayframecount,
					uid,
					Persons2::PlayerGhostAC->World.X,
					Persons2::PlayerGhostAC->World.Y,
					Persons2::PlayerGhostAC->World.Z,
					Persons2::PlayerGhostAC->hdg.a,
					Persons2::PlayerGhostAC->pitch.a,
					Persons2::PlayerGhostAC->roll.a,
					Persons2::PlayerGhostAC->vel_
					);
			}
#endif
			_DPlay.CheckGhost();

			_DPlay.AddDeltas(Persons2::PlayerGhostAC,TRUE,4);
			_DPlay.PredictMove(Persons2::PlayerGhostAC);
			_DPlay.AddDeltas(Persons2::PlayerGhostAC,FALSE,4);

			_DPlay.BackupGhost();
		}
		else
		{
#ifdef DEBUGMOVE
				if ((_Replay.Record || _Replay.Playback || _DPlay.Implemented) && entry->Status.size==AIRSTRUCSIZE )
				{
					ULong m=entry->movecode;
					ULong man=((AirStrucPtr)entry)->ai.manoeuvre;
					UWord uid=entry->uniqueID.count;

					fprintf(fp,"ID=%x MO=%d MA=%d X=%d Y=%d Z=%d H=%d P=%d R=%d V=%d \n",
							uid,
							m,
							man,
							entry->World.X,
							entry->World.Y,
							entry->World.Z,
							entry->hdg.a,
							entry->pitch.a,
							entry->roll.a,
							entry->vel_
							);
			}

#endif
			AutoMoveCodeTypeSelect	lastmovecode=entry->movecode;
  			if (entry->uniqueID.commsmove)
 			{
				if (entry->shape!=EMPTY)
				{

					if (!mobileitem::currworld->vp->Accel())
					{

						AirStrucPtr	ac = AirStrucPtr(entry);

						ac->fly.rpm = ac->fly.rpm1 = 2000;

						ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(ac->shape);
						if (sdptr->AnimDataSize == AIRCRAFTANIM)
						{
							AircraftAnimData*	adptr = (AircraftAnimData*)ac->Anim;
							adptr->acrpm = (ac->fly.rpm * 3)/5;
							adptr->acrpm1 = (ac->fly.rpm1 * 3)/5;
						}
						else
						{
							if (sdptr->AnimDataSize == SIMPLEAIRCRAFTANIM)
							{
								SimpleAircraftAnimData*	adptr = (SimpleAircraftAnimData*)ac->Anim;
								adptr->acrpm = (ac->fly.rpm * 3)/5;
							}
						}

						_DPlay.PredictMove((AirStrucPtr)entry);
					}
					else
					{

						entry->movecode=AUTO_COMMSACCEL;
						if (getenv("BOB_TRACE_LOOP") && entry == Persons2::PlayerSeenAC) {
							static long a1 = 0;
							if ((a1++ % 300) == 0) fprintf(stderr, "[loop] player -> MoveItem SITE-A (accel) %ld\n", a1), fflush(stderr);
						}
						MoveItem(entry,world);
					}

					AirStrucPtr ac = AirStrucPtr(entry);
					if(ac->fly.pModel)
					{
						ac->fly.pModel->Pos.x = ac->World.X;
						ac->fly.pModel->Pos.y = ac->World.Y;
						ac->fly.pModel->Pos.z = ac->World.Z;
					}
				}
			}
			else
			{
				ANGLES currhdg=entry->hdg;

				if(entry==Persons2::PlayerSeenAC)
				{
					_DPlay.UpdateBomberSeen();
					Three_Dee.viewer_oldhdg   = Persons2::PlayerSeenAC->hdg;
					Three_Dee.viewer_oldpitch = Persons2::PlayerSeenAC->pitch;
					Three_Dee.viewer_oldroll  = Persons2::PlayerSeenAC->roll;
				}

				MoveItem(entry,world);

				if(entry==Persons2::PlayerSeenAC)
				{
					AircraftAnimData*	adptr = (AircraftAnimData*)Persons2::PlayerSeenAC->Anim;
					static EngineInfo	enginedesc;						

					enginedesc.power = (Persons2::PlayerSeenAC->fly.rpm*255)/Persons2::PlayerSeenAC->classtype->maxrpm;
					if (enginedesc.power > 255)	enginedesc.power = 255;

#if BOB_LINUX
					if (getenv("BOB_TRACE_MOVE")) {
						static int mn = 0;
						if ((mn++ % 120) == 0)
							fprintf(stderr, "[move] rpm=%d vel=%d thrust%%=%d\n",
							        (int)Persons2::PlayerSeenAC->fly.rpm,
							        (int)Persons2::PlayerSeenAC->vel_,
							        (int)Persons2::PlayerSeenAC->fly.thrustpercent), fflush(stderr);
					}
#endif
					enginedesc.rpm_engine = Persons2::PlayerSeenAC->fly.rpm;
					enginedesc.rpm_starter = 0;
					enginedesc.rattle = adptr->ENGINELEFT;			
					enginedesc.cockpitnobble = 0;
					enginedesc.velocity = Persons2::PlayerSeenAC->vel_;
					enginedesc.xoffset = 0;

					_Miles.PlayEngine(Persons2::PlayerSeenAC,enginedesc,enginedesc);
			 
					int gunnerammo = adptr->weaponlaunchers[SHAPE.GetRearGunner_Index()].LoadedStores;
					OverLay.SetInfoLineVals(Persons2::PlayerSeenAC->vel_ * 0.001, gunnerammo, Persons2::PlayerSeenAC->World.Y * (3.2808 / 100), Persons2::PlayerSeenAC->hdg / 182, Persons2::PlayerSeenAC->fly.thrustpercent); 

					_DPlay.CheckGhost();
					_DPlay.UpdateBomberGhost();
					_DPlay.BackupGhost();
				}

				if (entry->uniqueID.changed)
				{
					if (entry->Status.size==AirStrucSize)
					{
						((AirStrucPtr)(entry))->fly.dhdg= (SWord)(entry->hdg - currhdg);
					}
				}
			}
		}
		AutoMoveCodeTypeSelect	nextmovecode=entry->movecode;
#ifndef	NDEBUG
		if(		(!entry->uniqueID.changed) && (entry->movecode != AUTO_SPAREAC)
			&&	(oldsector != 0xffff) && (oldsector != world.GetSector(*entry))		)
		{
#ifdef __WATCOMC__
				INT3();
#endif
#ifdef __MSVC__
				INT3;
#endif
		}
#endif
		if (entry->uniqueID.changed && oldsector!=0xFFFF)
		{
			UWord	newsector=	world.GetSector(*entry);
#ifdef NDEBUG
			if (newsector!=oldsector)
#endif
			{
#ifndef NDEBUG
				AirStrucPtr ac = NULL;
				if(entry->Status.size == AIRSTRUCSIZE)
					ac = AirStrucPtr(entry);
#endif
				world.RemoveFromSector(entry,oldsector);
				world.AddToWorld(entry);
			}
			entry->uniqueID.changed = FALSE;
		}
		else
			oldsector=oldsector;

#ifdef _OLDWORLD
		entry->OldWorld = entry->World;
		entry->OldSector = world.GetSector(*entry);
		for(MobileItemPtr mob = ACList; mob; mob = mob->nextmobile)
			if(mob != Persons2::PlayerGhostAC)
			{
				AirStrucPtr ac = AirStrucPtr(mob);
				if((mob->OldWorld.X != mob->World.X) || (mob->OldWorld.Z != mob->World.Z))
					INT3;
				if(mob->OldSector != world.GetSector(mob))
					INT3;
			}
#endif

		if(entry->Status.size == AIRSTRUCSIZE)
			AirStrucPtr(entry)->ai.moved = TRUE;

		entry=next;
	}
#ifdef DEBUGMOVE
	if (_Replay.Record || _Replay.Playback || _DPlay.Implemented)
	{
		fprintf(fp,"\n");
		fclose(fp);
	}
#endif
}

void mobileitem::MoveItem(MobileItemPtr entry,WorldStuff& world)
{

#ifndef NDEBUG

#endif

#ifndef	NDEBUG
#endif

#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_MOVECODE")) {
		static long _mc[64]; static long _n = 0;
		_mc[((int)entry->movecode) & 63]++;
		if ((_n++ % 4000) == 0) {
			fprintf(stderr,"[movecode] after %ld dispatches:", _n);
			for (int _i = 0; _i < 64; _i++) if (_mc[_i]) fprintf(stderr," %d=%ld", _i, _mc[_i]);
			fprintf(stderr,"  (AUTO_COMBAT=%d AUTO_FOLLOWWP=%d)\n", (int)AUTO_COMBAT, (int)AUTO_FOLLOWWP);
			fflush(stderr);
		}
	}
#endif
	switch (entry->movecode)
	{
	case AUTO_TRACKINGBOGIE:
		((AirStrucPtr) *entry)->Move().TrackBogey();
		break;
	case AUTO_TRACKINGBANDIT:
		((AirStrucPtr) *entry)->Move().TrackBandit();
		break;
	case AUTO_PRECOMBAT:
		((AirStrucPtr) *entry)->Move().AutoPreCombat();
		break;
	case AUTO_FOLLOWWP:
	case AUTO_TELLLEADER:
		((AirStrucPtr) *entry)->Move().AutoFollowWp();
		break;
	case AUTO_TRAININGTAKEOFF:
		entry->movecode = AUTO_TAKEOFF;
		((AirStrucPtr) *entry)->Move().AutoTakeOff();
		break;
	case AUTO_TRAININGLANDING:
		entry->movecode = AUTO_LANDING;
		((AirStrucPtr) *entry)->Move().AutoLanding();
		break;
	case AUTO_TRAININGFORMATION:
		entry->movecode = AUTO_FOLLOWWP;
		((AirStrucPtr) *entry)->Move().AutoFollowWp();
		break;
	case AUTO_FOLLOWTHELEADER:
		((AirStrucPtr)*entry)->Move().AutoFollowTheLeader();
		break;
	case AUTO_CRASHROLL:
		((AirStrucPtr) *entry)->Move().AutoCrashRoll();
		break;
	case AUTO_CRASHSKID:
		((AirStrucPtr) *entry)->Move().AutoCrashSkid();
		break;
	case AUTO_CRASHONEWHEEL:
		((AirStrucPtr) *entry)->Move().AutoCrashOneWheel();	
		break;
	case AUTO_CRASHNOSE:
		((AirStrucPtr) *entry)->Move().AutoCrashNose();	
		break;
	case AUTO_CRASHFLIP:
		((AirStrucPtr) *entry)->Move().AutoCrashFlip();	
		break;
	case AUTO_CRASHTUMBLE:
		((AirStrucPtr) *entry)->Move().AutoCrashTumble();	
		break;
	case AUTO_WAIT4TIME:
		((AirStrucPtr) *entry)->Move().AutoWait4Time();
		break;
	case AUTO_TAKEOFF:
		((AirStrucPtr) *entry)->Move().AutoTakeOff();
		break;
	case AUTO_COMBAT:
#if defined(BOB_LINUX)
		if (getenv("BOB_TRACE_ACM")) {
			static long _ac = 0;
			if ((_ac++ % 200) == 0) { fprintf(stderr,"[acm] AirCombat ticks=%ld\n", _ac); fflush(stderr); }
		}
		bob_ai_vis_tick((AirStrucPtr) *entry);
#endif
		((AirStrucPtr) *entry)->AirCombat();
		break;
	case AUTO_NOPPILOT:

#if defined(BOB_LINUX)
		{	static int old = -1; if (old < 0) old = getenv("BOB_REPLAY_RND_OLD") ? 1 : 0;
			if (!_Replay.Playback || (!old && entry->Status.size != AIRSTRUCSIZE))
				entry->vel_ = entry->vel_x = entry->vel_y = entry->vel_z = 0;
		}
#else
		if (!_Replay.Playback)
			entry->vel_ = entry->vel_x = entry->vel_y = entry->vel_z = 0;
#endif

		if (entry==Persons2::PlayerSeenAC)
		{
			_DPlay.ResurrectMe(Persons2::PlayerSeenAC,false);
		}
		break;
	case GROUND_TAXI:
		((FormationItemPtr) *entry)->AutoTaxi();
	break;
	case GROUND_CORNERUPTO:
		((FormationItemPtr) *entry)->AutoTaxiCornerUpTo();
	break;
	case GROUND_CORNERTURN:
		((FormationItemPtr) *entry)->AutoTaxiCornerTurn();
	break;

	case GROUND_TOGLOBREF:
		((FormationItemPtr) *entry)->WaitToTaxi();
		break;
	case AUTO_SPIRAL2GROUND:
		((AirStrucPtr) *entry)->Move().AutoSpiral2Ground(world);
		break;
	case AUTO_RESURRECT:
		((AirStrucPtr) *entry)->Move().AutoResurrect((AirStrucPtr)entry);
		break;
	case AUTO_DEATHSEQUENCE:
		((AirStrucPtr) *entry)->Move().AutoDeathSequence();
		break;
	case AUTO_DEATHGLIDE:
		((AirStrucPtr) *entry)->Move().AutoDeathGlide();
		break;
	case AUTO_LANDING:
		((AirStrucPtr) *entry)->Move().AutoLanding();
		break;
	case AUTO_STRAFFE:
		((AirStrucPtr) *entry)->Move().AutoStraffe();
		break;
	case AUTO_BOMB:
		((AirStrucPtr) *entry)->Move().AutoBomb();
		break;
	case AUTO_HITWATER:
		((AirStrucPtr) *entry)->Move().AutoCrashSkid();
		break;
	case AUTO_ACCELERATE:
		((AirStrucPtr) *entry)->Move().AutoAccelerate();
		break;
	case AUTO_MISSIONDICETHROW:
		((AirStrucPtr) *entry)->Move().MoveMissionDiceThrow();
		break;
	case AUTO_COMMSACCEL:
		((AirStrucPtr) *entry)->Move().AutoCommsAccel();
		break;
	case GROUND_BLOKE:
	case GROUND_BLOKEFREAK:
		((FormationItemPtr) *entry)->AutoBloke();
		break;
	case GROUND_EMERGENCY:
		((FormationItemPtr) *entry)->AutoEmergencyVehicle();
		break;
	case GROUND_HALTTRUCK:
		((FormationItemPtr) *entry)->AutoSlowTaxi();
		break;
	}
	if(entry->Status.size == AIRSTRUCSIZE)
	{
		AirStrucPtr ac = AirStrucPtr(entry);
		ac->weap.ShootDelay = ac->weap.ShootDelay - Timer_Code.FRAMETIME;
		if(ac->weap.ShootDelay < 0)
			ac->weap.ShootDelay = 0;
	}
}

extern void	CheckE3();
void TransientItem::MoveTransList(TransientItemPtr entry,WorldStuff& world)
{
	currworld=&world;
	while (entry)
	{
		TransientItemPtr	next= entry->nexttrans;
		if (entry->movecode != MOBILE_NOPPILOT)
		{
			UWord	oldsector=	world.GetSector(*entry);
	
			MoveTransItem(entry,world);
	
			if (oldsector!=world.GetSector(*entry))
			{
				world.RemoveFromSector((TransientItemPtr)entry,oldsector);
				world.AddToWorld((TransientItemPtr)entry);
			}
		}

		entry=next;
	}

	Land_Scape.ManageSmokeClouds();
}

void TransientItem::MoveTransItem(TransientItemPtr entry,WorldStuff& world)
{
	switch (entry->movecode)
	{
  	case	MOBILE_BURNIT:			Trans_Obj.MobileExplosion(entry,world);	break;
 	case	MOBILE_CRATER:			Trans_Obj.MobileCrater(entry,world);	break;
	case	MOBILE_BULLET:			Trans_Obj.MobileBullet(entry,world); 	break;
	case    MOBILE_DEADACPART:		Trans_Obj.MobileDeadACPart(entry,world);break;
	case 	MOBILE_SMOKETRAIL:		Trans_Obj.MobileSmokeTrail(entry,world);break;
	case 	MOBILE_GANDF:			Trans_Obj.MobileGAndF(entry,world);		break;
	case 	MOBILE_GROUNDEXP:		Trans_Obj.MobileGroundExp(entry,world);	break;
	case 	MOBILE_DEBRIS:			Trans_Obj.MobileGroundDebris(entry,world);	break;
	case 	MOBILE_FIRE:			Trans_Obj.MobileFire(entry,world);	break;
	case 	MOBILE_TROOP:			Trans_Obj.MobileTroop(entry,world);	break;
	case 	MOBILE_PARACHUTE:		Trans_Obj.MobileParachute(entry,world);	break;
	case 	MOBILE_BARAGE:			Trans_Obj.MobileBarage(entry,world);	break;
	case 	MOBILE_DELEXP:			Trans_Obj.MobileDelayedExplosion(entry,world);	break;
	case 	MOBILE_FLAK:			Trans_Obj.MobileFlak(entry,world);	break;
	case 	MOBILE_RICOCHET:		Trans_Obj.MobileSparkTrail(entry,world);	break;
	case 	MOBILE_ATEAM:			Trans_Obj.MobileATeam(entry,world);	break;
	case 	MOBILE_BOMBDROP:		Trans_Obj.MobileBombDrop(entry,world);	break;
	case 	MOBILE_BIGEXP:			Trans_Obj.MobileBigExplosion(entry,world);	break;
	case 	MOBILE_MOVSMK:			Trans_Obj.MobileMovingSmoke(entry,world);	break;
	case 	MOBILE_STATIONARY:		Trans_Obj.MobileRicochetSmoke(entry,world);	break;
	case 	MOBILE_PUFFTRAVEL:		Trans_Obj.MobilePuffTravel(entry,world);	break;
	case 	MOBILE_BIRD:			Trans_Obj.MobileBird(entry,world);	break;
	case 	MOBILE_AMMODEATH:		Trans_Obj.MobileAmmoBoxes(entry,world);	break;
	case 	MOBILE_MUSHROOM:		Trans_Obj.MobileDummyBomb(entry,world);	break;
	case 	MOBILE_ROCKET:			Trans_Obj.MobileRocket(entry,world);	break;
	case 	MOBILE_CLONEGUN:		Trans_Obj.MobileCloneGun(entry,world);	break;
	case 	MOBILE_TIMEREXPLOSION:	Trans_Obj.MobileTimerExplosion(entry,world);	break;
	case 	MOBILE_NAPALM:			Trans_Obj.MobileNapalm(entry,world);	break;
	case 	MOBILE_DODAMAGE:		Trans_Obj.MobileDoDamage(entry,world);	break;
	case 	MOBILE_THUG:			Trans_Obj.MobileThuggery(entry,world);	break;
	case 	MOBILE_SMALLTHUG:		Trans_Obj.MobileSmallThug(entry,world);	break;
	case 	MOBILE_FUELDROP:		Trans_Obj.MobileFuelDrop(entry,world);	break;
	case 	MOBILE_DEADBRIDGE:		Trans_Obj.MobileDeadBridge(entry,world);	break;
	case 	MOBILE_COLLAPSE:		Trans_Obj.MobileCollapse(entry,world);	break;
	case 	MOBILE_SCALEFIST:		Trans_Obj.MobileScaleFist(entry,world);	break;
	case 	MOBILE_CANOPY:			Trans_Obj.MobileCanopy(entry,world);	break;
	case 	MOBILE_SINK:			Trans_Obj.MobileSink(entry,world);	break;
	case 	MOBILE_FLARE:			Trans_Obj.MobileFlare(entry,world);	break;
	case 	MOBILE_SUPERBOMB:		Trans_Obj.MobileSuperBomb(entry,world);	break;
	case 	MOBILE_DEADAC:			Trans_Obj.MobileDeadAC(entry,world);	break;
	case 	MOBILE_FUELFIRE:		Trans_Obj.MobileFuelFire(entry,world);	break;
	case 	MOBILE_FIRESMOKE:		Trans_Obj.MobileSmokeBlob(entry,world);	break;
	case 	MOBILE_DEADBALLOON:		Trans_Obj.MobileDeadBalloon(entry,world);break;
	case 	MOBILE_PAC:				Trans_Obj.MobilePAC(entry,world);break;
	case	MOBILE_ENGINESTART:		Trans_Obj.MobileEngineStart(entry,world);break;
	case	MOBILE_BOMB1STFRAME:	Trans_Obj.MobileBomb1stFrame(entry,world);break;

	}
}

void AirStruc::AddToList()
{
	if (uniqueID.count<SagBANDEND)
	{
		nextmobile=SAGList;
		SAGList=*this;
		Art_Int.Add(this);
	}
	else
	{
		nextmobile=ACList;
		ACList=*this;
		if(		(!formpos && movecode != AUTO_SPAREAC)
			&&	((this != Persons2::PlayerSeenAC) || (!Persons2::PlayerSeenAC->fly.expandedsag))	)
			Art_Int.Add(this);
	}
}

void mobileitem::AddToList()
{
	nextmobile=MobileList;
	MobileList=*this;
}

void TransientItem::AddToList()
{
	nexttrans=TransientList;
	TransientList=this;

	this->uniqueID.count=(UniqueID)_DPlay.FrameCount;

	if (Launcher->Status.size==TRANSIENTSIZE)
	{
		this->CollTestEnabled=((TransientItemPtr)Launcher)->CollTestEnabled;
		this->CollSuccessTrans=((TransientItemPtr)Launcher)->CollSuccessTrans;
	}
	else
	if ((Launcher==Persons2::PlayerSeenAC && !_Replay.Playback)
	|| (!_DPlay.Implemented && !_Replay.Record && !_Replay.Playback))
	{

		this->CollTestEnabled=TRUE;
		this->CollSuccessTrans=TRUE;
	}
	else if (!Launcher->uniqueID.commsmove && Launcher!=Persons2::PlayerSeenAC)
	{

		this->CollTestEnabled=TRUE;

		this->CollSuccessTrans=FALSE;
	}
	else
	{

		this->CollTestEnabled=FALSE;
		this->CollSuccessTrans=FALSE;
	}

}

void	mobileitem::ExecuteWayPointAction ()
{
	if (	Status.size==AIRSTRUCSIZE 
		&&	AirStrucPtr(*this)->fly.numinsag>1)
	{
		AirStrucPtr(*this)->SAG().SAGWPAction();
		return;
	}

	AutoMoveCodeTypeSelect	oldmove=movecode;
	WayPointPtr	oldwp=waypoint;
	if (waypoint)
		DoWayPointAction(oldmove,oldwp,waypoint->action);
	else
		DoWayPointAction(oldmove,oldwp,wpforcelanding);
	if (Status.size==AIRSTRUCSIZE)
	{
		AirStrucPtr a=*this;
		if((oldwp->wpname == WPNAME_IP) && (a->follower))
			_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_INITIALPOINT, MSG_FACCONTACT_X, a, NULL, a->Follower()));
		if (	a->ai.eventlog->stage==EventLog::TAKEOFF
			&&	waypoint && waypoint->target
			)
		{
			if	(	waypoint->action==wpbombno
				||	waypoint->action==wpengagetargetno
				||	waypoint->action==wpdivebombstraffeno
				||	waypoint->action==wpballoonbustno
				)
			{
				_Miles.SequenceAudible(FIL_MUSIC_OBJECTIVE_SIGHTED);
			}
		}
	}
}

void	mobileitem::DoWayPointAction (AutoMoveCodeTypeSelect	oldmove,WayPointPtr	oldwp,BFieldWaypointActions action)
{
	if(Status.size == AIRSTRUCSIZE)
	{
		AirStrucPtr a = AirStrucPtr(this);
		a->information = IF_OUT_POS;
		a->manoeuvretime = 0;

		if(Manual_Pilot.controlmode == ManualPilot::AUTOACCEL_WAYPT)
			if((a == Persons2::PlayerSeenAC) || (a == Persons2::PlayerGhostAC))
				OverLay.CancelAccel();

		if((Manual_Pilot.controlmode == ManualPilot::AUTOACCEL_MISS) && (oldwp->wpname == WPNAME_IP))
			if((a == Persons2::PlayerSeenAC) || (a == Persons2::PlayerGhostAC))
				OverLay.CancelAccel();
	}

	if (movecode==oldmove && waypoint==oldwp)
	{
		if (waypoint)
		{
			if (!waypoint->Status.deadtime && this==Manual_Pilot.ControlledAC2)
			{
			}
		}


		switch (action)
		{
		case	wpatakeoffno:
		case	wpacircleno:
		case	wptruckbridge:
		case	wptruckescort:
		case	wpengagetargetno:
				NextWayPoint ();
		break;
		case	wpacnoactionno:
			{
				NextWayPoint ();
				if(Status.size != AIRSTRUCSIZE)
					break;

				if(AirStrucPtr(this)->formpos)
					break;

				AirStrucPtr AC = *this;
				AirStrucPtr callee = AC->PlayerInGroup();
				if((callee) && (!AC->AcIsPlayer()))
				{
					AirStrucPtr AC = *this;
					AirStrucPtr callee = AC->PlayerInGroup();
					if((callee) && (callee != AC))
					{
						AC->InterceptandRange(AC->waypoint);
						SWord dhdg = SWord(AC->hdg) - SWord(AC->HdgIntercept);
						bool sentmessage = false;
						if(((AC->formation & FORMTYPE_WING) == FTW_SCWARM) || ((AC->formation & FORMTYPE_WING) == FTW_BSCRWARM))
						{
								if(dhdg > ANGLES_45Deg)
								{
									_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_TURNRIGHT, MSG_NEW_HEADING, AC, NULL, callee));
									sentmessage = true;
								}
								else if(-dhdg > ANGLES_45Deg)
								{
									_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_TURNLEFT, MSG_NEW_HEADING, AC, NULL, callee));
									sentmessage = true;
								}
								if(sentmessage)
									for(AirStrucPtr nf = AC; nf; nf = nf->fly.nextflight)
										for(AirStrucPtr f = nf; f; f = f->Follower())
										{
											if((f->formation & FORMTYPE_WING) == FTW_SCWARM)
												f->formation = (f->formation % FORMTYPE_WING) | FTW_BSCRWARM;
											else
												f->formation = (f->formation % FORMTYPE_WING) | FTW_SCWARM;
											f->information = IF_OUT_POS;
										}
						}
						if(!sentmessage)
							if((dhdg > ANGLES_20Deg) || (-dhdg > ANGLES_20Deg))
							{
								_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_TURNTONEWWAYPOINT, MSG_NEW_HEADING, AC, waypoint, callee));
								if(waypoint->World.Y <= World.Y)
									_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_LINER, MSG_NEW_SPEED, AC, waypoint, callee));
							}
					}
				}
				break;
			}
		case	wpdmbtrknoactno:
				NextWayPoint ();
				movecode=GROUND_CORNERTURN;
				action=wpretrywp;
		break;
		case	wpcheckfordamage:
				movecode=GROUND_CORNERTURN;
				action=wpretrywp;
				EmergencyService();
		break;
		case	wpretrywp:
		if (movecode==GROUND_TAXI)
			movecode=GROUND_CORNERUPTO;
		break;

		case	wpballoonbustno:
		case	wpdivebombstraffeno:
			StartStraffe();
		break;

		case	wpbombno:
		case	wpattackconvoyno:
			StartBombing();
		break;

		case	wpreccyno:
 		case	wpartspotno:
				KillItNow();
		break;

		case	wpteleportnext:
			TeleportWayPoint();
		break;

		case	wpstoploopchkno :
			action=EndLoopWayPoint();
		break;

		case	wpbreakloop :
		case	wpstartloopno:
			action=MidLoopWayPoint();
		break;
		
		case	wpforcebreakloop:
			ForceBreakLoopWayPoint();
		break;

		case	wpwaituntildeadno :
			WaitDeadWayPoint();
		break;
		case	wpalandingno:
			LandingWayPoint();
		break;
		case	wpdisperseno:
			FormationItemPtr(*this)->DisperseWayPoint();
		break;
		case	WP_fighterlimit:
			FormationItemPtr(*this)->NextWayPoint();
			FormationItemPtr(*this)->FighterLimitWayPoint();
		break;


		case	wpdmbtrkstopno:
		case	wpstopno:
			vel_x=vel_y=vel_z=0;
			movecode=AUTO_NOPPILOT;

		break;
		case wpforcelanding:
		{
			AirStrucPtr ac = AirStrucPtr(*this);
			if((nationality == NAT_RAF) && (ac->classtype->aerobaticfactor == AEROBATIC_HIGH))
			{
				if(		(waypoint->target->World.X != waypoint->World.X)
					||	(waypoint->target->World.Y != waypoint->World.Y)
					||	(waypoint->target->World.Z != waypoint->World.Z)	)
				{
					SLong totfuel  = 0;
					SLong fuelleft = 0;
					for(SWord i = 0; i < 4; i++)
					{
						totfuel  += ac->classtype->fueltankcap[i];
						fuelleft += ac->fly.fuel_content[i] / 1000;
					}
					if(fuelleft < totfuel / 4)
						waypoint->target->World = waypoint->World;
					else
					{
						const COORDS3D offsetE = { 1000000, 0, -1000000};
						const COORDS3D offsetW = {-1000000, 0, -1000000};
						if(		(waypoint->target->World.X == waypoint->World.X + offsetE.X)
							&&	(waypoint->target->World.Y == waypoint->World.Y + offsetE.Y)
							&&	(waypoint->target->World.Z == waypoint->World.Z + offsetE.Z)	)
						{
							waypoint->target->World.X = waypoint->World.X + offsetW.X;
							waypoint->target->World.Y = waypoint->World.Y + offsetW.Y;
							waypoint->target->World.Z = waypoint->World.Z + offsetW.Z;
						}
						else
						{
							waypoint->target->World.X = waypoint->World.X + offsetE.X;
							waypoint->target->World.Y = waypoint->World.Y + offsetE.Y;
							waypoint->target->World.Z = waypoint->World.Z + offsetE.Z;
						}
						break;
					}
				}
			}
			
			movecode = AUTO_LANDING;
			if (Anim!=NULL)
				SHAPE.NavigationLightsActive(this, TRUE);
			AirStrucPtr AC = *this;
			AC->ai.ManStep = 0;
			AC->SetManoeuvreTime(0);
			
			if(AC->formpos == 0)
			{
				AirStrucPtr ThePlayer = AC->PlayerInGroup();
				if( (AC != ThePlayer))
				{
					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_GIMMEAVECTOR, MSG_STATUSRESPONSE_DELAY_LP_RPT, AC, AC->ai.homebase, AC));

					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_CALLEE_STEER_RANGE, MSG_STATUSRESPONSE_DELAY_LP_RPT, VOICE_TOWER, AC->ai.homebase, AC));

					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_SURFACEWINDREQUEST, MSG_WIND_REQUEST, AC, AC->ai.homebase, AC));

					ScriptTables windrep = SCRIPT_NOWIND;
			 		if(Save_Data.flightdifficulty [FD_WINDEFFECTS])
						if(Save_Data.flightdifficulty [FD_WINDGUSTS])
							windrep = SCRIPT_CALLEE_SURFACEWIND_BEARINGNO_SPEED_GUSTS;
						else
							windrep = SCRIPT_CALLEE_SURFACEWIND_BEARINGNO_SPEED;
					
					_Radio.TriggerMsg(MESSAGE_STRUC(windrep, MSG_STATUSRESPONSE_DELAY_LP_RPT, VOICE_TOWER, NULL, AC));
				}
			}
			
			if(AC->classtype->aerobaticfactor == AEROBATIC_LOW)
			{
				bool sentmessage = false;
				for(int i = SagBAND; i < SagBANDEND; i++)
				{
					AirStrucPtr as = Persons2::ConvertPtrUID(UniqueID(i));
					if((as) && (as->nationality == AC->nationality) && (as->classtype->aerobaticfactor == AEROBATIC_HIGH))
					{
						if((as->fly.numinsag > 0) && (as->fly.expandedsag))
							as = as->fly.expandedsag;
						if(as->fly.leadflight == AC)
						{
							as->fly.leadflight = NULL;
							if(!sentmessage)
							{
								_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_THANKSANDGO, MSG_MIGREPORTED, AC, NULL, as));
								sentmessage = true;
							}
						}
					}
				}
			}
				
			break;
		}

		case	wp_start_cas:
		break;

		case	wp_threat_combfriendly:
		case	wp_threat_engfriendly:
		case	wp_threat_firing:
		case	wp_threat_weapon:
		case	wp_threat_danger:
		case	wp_threat_engage:
		case	wp_threat_any:
			assert (Status.size==AIRSTRUCSIZE);
			AirStrucPtr(*this)->ai.threatlevel=tThreatLevel(action-wp_threat_combfriendly);
			NextWayPoint();
		break;


		}
	}

		if (Status.size>=FormationSize)
		{
			FormationItemPtr	f=*this;
			if(f->follower)
				f->follower->DoWayPointAction(oldmove,oldwp,action);
			elseif (Status.size==AirStrucSize)
				if(f->leader && ((AirStrucPtr)*f->leader)->fly.nextflight)
					((AirStrucPtr)*f->leader)->fly.nextflight->DoWayPointAction(oldmove,oldwp,action);
				elseif (((AirStrucPtr)*this)->fly.nextflight)
					((AirStrucPtr)*this)->fly.nextflight->DoWayPointAction(oldmove,oldwp,action);
		}

}

void	AirStruc::CheckManualCourse()
{
	if(Status.deadtime)
		return;

#ifdef PRINT_MANUAL

#pragma warnmsg("*****  DIRTY HACK ***** GHOST VELOCITY STOMPED *****")
#pragma warnmsg("*****  DIRTY HACK ***** GHOST VELOCITY STOMPED *****")
#pragma warnmsg("*****  DIRTY HACK ***** GHOST VELOCITY STOMPED *****")

	Persons2::PlayerGhostAC->vel_ = Persons2::PlayerSeenAC->vel_;

PrintVar(0, 0, "Movecode %.0f ", FP(movecode));
PrintVar(0, 1, "Waypoint %.0f ", FP(waypoint->wpname));
COORDS3D wp = waypoint->World;
if(waypoint->target)
{	wp.X += waypoint->target->World.X;	wp.Y += waypoint->target->World.Y;	wp.Z += waypoint->target->World.Z;	}
InterceptandRange(&wp);
PrintVar(0, 2, "Dist     %.0f ", FP(Range / 100));
PrintVar(0, 3, "Heading  %.0f ", FP(UWord(HdgIntercept) / 182));

#endif

	switch(movecode)
	{
		case AUTO_TAKEOFF:
		case AUTO_TRAININGTAKEOFF:
		{
			if(World.Y > ai.homebase->World.Y + FT_100)
				movecode = AUTO_FOLLOWWP;
			break;
		}

		case AUTO_FOLLOWWP:
		{
			if(FlyEscortTo())
			{
				AirStrucPtr leadac = Leader();
				if(!leadac)
					leadac = fly.leadflight;

				InterceptandRange(PositionWRTLeader());
				if(Range < METRES100)
					information = IF_NEAR_POS;
				else
				{
					information = IF_OUT_POS;
					leadac->slowdownleader = TRUE;
					if(fly.leadflight)
						fly.leadflight->slowdownleader = TRUE;
					int r = (int)FSqrt(Range / METRES500);
					if(ai.desiredrange)
					if(r > ai.desiredrange)
					{
						if(r < 2)
							_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_CLOSEUP, MSG_FORMATIONFLYING_RPT, leadac, NULL, this));
						else if(r < 4)
							_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_CLOSER, MSG_FORMATIONFLYING_RPT, leadac, NULL, this));
						else if(r < 8)
							_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_GETBACK, MSG_FORMATIONFLYING_RPT, leadac, NULL, this));
						else
							_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_GETCLOSER, MSG_FORMATIONFLYING_RPT, leadac, NULL, this));
					}
					ai.desiredrange = r;

				}
	
				if((!(leadac->fly.pModel->FrameCount & 0xFF)) && (leadac->Distance3DSquared(&World) < FP(METRES15) * FP(METRES15)))
					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_NOTTHATCLOSE, MSG_FORMATIONFLYING_RPT, leadac, NULL, this));
			}
			else
			{
				if((fly.leadflight) && (waypoint->NextWP(this) == fly.leadflight->waypoint))
				{
					if(Distance3DSquared(FindDesPos()) < FP(desposrange + METRES10KM) * FP(desposrange + METRES10KM))
						ExecuteWayPointAction();
				}
				else
				{
					COORDS3D thiswpworld = waypoint->World;
					if(waypoint->target)
					{
						thiswpworld.X += waypoint->target->World.X;
						thiswpworld.Z += waypoint->target->World.Z;	
					}
					thiswpworld.Y = World.Y;
					FP dist2wp = Distance3DSquared(&thiswpworld);

					if(waypoint->range)
					{
						if(dist2wp < FP(waypoint->range) * FP(waypoint->range))
							ExecuteWayPointAction();
					}
					else
					{
						WayPointPtr	nextwp = waypoint->NextWP(this);
						if(nextwp != waypoint)
						{
							COORDS3D nextwpworld = nextwp->World;
							if(nextwp->target)
							{
								nextwpworld.X += nextwp->target->World.X;
								nextwpworld.Z += nextwp->target->World.Z;	
							}
							nextwpworld.Y = World.Y;
							FP dist2apart =		FP(nextwpworld.X - thiswpworld.X) * FP(nextwpworld.X - thiswpworld.X)
											+	FP(nextwpworld.Z - thiswpworld.Z) * FP(nextwpworld.Z - thiswpworld.Z);
							FP dist2next = Distance3DSquared(&nextwpworld);
							if(		((dist2wp < dist2apart * 0.05) && (dist2next < dist2apart))
									)
								ExecuteWayPointAction();
						}
						else
							if(dist2wp < FP(waypoint->range + METRES1000) * FP(waypoint->range + METRES1000))
								ExecuteWayPointAction();
					}
				}
			}
			break;
		}

		case AUTO_BOMB:
		{
			if((ai.ManStep == 0) && (!formpos))
			{
				for(AirStrucPtr ld = this; ld; ld = ld->fly.nextflight)
					for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
						ac->ai.ManStep = 1;
				ai.ManStep = 3;
			}

			if(ai.ManStep == 15)
			{
				bool exitbomb = true;
				for(AirStrucPtr ld = this; ld; ld = ld->fly.nextflight)
					for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
						if(ac->ai.ManStep != 15)
							exitbomb = false;
				if(exitbomb)
					for(AirStrucPtr ld = this; ld; ld = ld->fly.nextflight)
						for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
						{
							ac->movecode = AUTO_FOLLOWWP;
							ac->waypoint = ac->waypoint->NextWP(ac);
							ac->information = IF_OUT_POS;
							ac->manoeuvretime = 0;
						}
			}
		}
		
		case AUTO_TRAININGFORMATION:
		{
			static bool finished;
			static SLong timeinform;
			const SLong totaltime = 2 * 60 * SECS100;
			const FP gooddist2 = FP(METRES100) * FP(METRES100);
			const FP baddist2  = FP(METRES500) * FP(METRES500);
			const FP goodscore   = 0.8;
			const FP badscore    = 0.5;

			if((!_Replay.Playback) && (Persons2::PlayerSeenAC->fly.pModel->FirstCycle))
			{
				finished = false;
				timeinform = 0;
				SetManoeuvreTime(totaltime);
			}

			AirStrucPtr lead = FindFormpos0();
			if((!finished) && (lead) && (lead != this))
			{
				despos = *PositionWRTLeader();
				FP dist2 = Distance3DSquared(&despos);

				if(dist2 > baddist2)
				{
					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_WHATHELLDOING, MSG_STATUS, lead, NULL, this));
					finished = true;
				}
				else if(dist2 < gooddist2)
					timeinform += Timer_Code.FRAMETIME;

				if(!TimeLeft())
				{
					FP score = timeinform / totaltime;
					if(score > goodscore)
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_GOOD, MSG_STATUS, lead, NULL, this));
					else if(score > badscore)
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_NOTBAD, MSG_STATUS, lead, NULL, this));
					else
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_NOTGOOD, MSG_STATUS, lead, NULL, this));

					finished = true;
				}
			}
			break;
		}
	}
}
		
#if defined(BOB_LINUX)
static int bob_cool_on() { static int on = -1; if (on < 0) { const char* e = getenv("BOB_COOLANT"); on = (e && e[0] == '0') ? 0 : 1; } return on; }
static int bob_cool_tr() { static int t = -1; if (t < 0) t = getenv("BOB_TRACE_COOLANT") ? 1 : 0; return t; }
static int bob_cool_liquid(AirStrucPtr ac)
{	if (!ac || !ac->classtype) return 0;
	switch (int(ac->classtype->visible)) {
	case int(SPIT): case int(HURR): case int(DEF): case int(ME109): case int(ME110): case int(JU87): case int(JU88): case int(HE11): return 1;
	default: return 0; } }
struct BobCool { unsigned key; float c[2], T[2], acc[2], cs, tr, vap, twt, bailt; int sev[2]; char dead[2], glided, leak[2], twlog, bailing, twgo; };
extern void bob_coolant_radio(AirStrucPtr, ItemPtr);
static BobCool bob_cool_tab[512];
static BobCool* bob_cool_find(unsigned id, bool make)
{	const unsigned key = id + 1; unsigned h = (key * 2654435761u >> 12) & 511;
	for (int n = 0; n < 512; n++, h = (h + 1) & 511)
	{	BobCool& e = bob_cool_tab[h];
		if (e.key == key) return &e;
		if (e.key == 0) { if (!make) return NULL; memset(&e, 0, sizeof e); e.key = key; return &e; } }
	return NULL; }
static UByte* bob_cool_eng(AirStrucPtr ac, int k)
{	if (ac->Anim == NULL) return NULL;
	if (ac->fly.numinsag) { SimpleAircraftAnimData* s = (SimpleAircraftAnimData*)ac->Anim; return k ? &s->ENGINERIGHT : &s->ENGINELEFT; }
	AircraftAnimData* a = (AircraftAnimData*)ac->Anim; return k ? &a->ENGINERIGHT : &a->ENGINELEFT; }
static void bob_cool_start(AirStrucPtr ac, int k, int sev, const char* why)
{	if (!bob_cool_liquid(ac)) return;
	BobCool* e = bob_cool_find(ac->uniqueID.count, true); if (!e) return;
	const bool instant = sev >= 9;
	if (sev < 1) sev = 1; if (sev > 3) sev = 3;
	if (!e->leak[k]) { e->leak[k] = 1; e->c[k] = 1.f; e->T[k] = 100.f; e->sev[k] = sev;
		if (ac == Persons2::PlayerSeenAC && !e->leak[k ^ 1]) bob_coolant_radio(ac, BoxCol::Col_Shooter); }
	else if (e->sev[k] < 3) e->sev[k] = (sev > e->sev[k]) ? sev : e->sev[k] + 1;
	if (instant) { e->c[k] = 0.f; e->T[k] = 260.f; UByte* d = bob_cool_eng(ac, k); if (d) *d = 254; }
	if (bob_cool_tr()) fprintf(stderr, "[coolant] LEAK id=0x%x type=%d engine=%d severity=%d (%s) rate=%.3f/s quantity=%.2f T=%.0f\n", (unsigned)ac->uniqueID.count,
		int(ac->classtype->visible), k, e->sev[k], why, 1.0 / (e->sev[k] == 1 ? 40.0 : (e->sev[k] == 2 ? 20.0 : 13.0)), double(e->c[k]), double(e->T[k])); }
void bob_coolant_hit(ItemPtr it, int flagoff, int oldv, int newv)
{	if (!bob_cool_on() || !it || it->Status.size != AIRSTRUCSIZE || newv <= oldv) return;
	AirStrucPtr ac = AirStrucPtr(it); if (ac->Anim == NULL || !bob_cool_liquid(ac)) return;
	int k = -1, pm = 0;
	if (ac->fly.numinsag) { SimpleAircraftAnimData* s = (SimpleAircraftAnimData*)ac->Anim;
		if (flagoff == int((UByte*)&s->ENGINELEFT - (UByte*)s)) { k = 0; pm = 35; } else if (flagoff == int((UByte*)&s->ENGINERIGHT - (UByte*)s)) { k = 1; pm = 35; } }
	else { AircraftAnimData* a = (AircraftAnimData*)ac->Anim;
		if (flagoff == int((UByte*)&a->ENGINELEFT - (UByte*)a)) { k = 0; pm = 35; }
		else if (flagoff == int((UByte*)&a->ENGINERIGHT - (UByte*)a)) { k = 1; pm = 35; }
		else if (flagoff == int((UByte*)&a->FRONT - (UByte*)a)) { k = 0; pm = 15; }
		else if (flagoff == int((UByte*)&a->LEFTWINGIN - (UByte*)a) || flagoff == int((UByte*)&a->RIGHTWINGIN - (UByte*)a)) { k = 0; pm = 8; } }
	if (k < 0) return;
	unsigned h = unsigned(ac->uniqueID.count) * 2654435761u; h ^= unsigned(flagoff) * 40503u + unsigned(oldv) * 977u + unsigned(newv) * 131u; h ^= h >> 15; h *= 2246822519u; h ^= h >> 13;
	const int roll = int(h % 100);
	if (bob_cool_tr()) fprintf(stderr, "[coolant] hit id=0x%x byte+%d %d->%d chance %d%% roll %d %s\n", (unsigned)ac->uniqueID.count, flagoff, oldv, newv, pm, roll, roll < pm ? "LEAK" : "no leak");
	if (roll < pm) bob_cool_start(ac, k, 1 + (newv - oldv >= 40) + (newv >= int(BS_DAMLV2)), "hit"); }
float bob_coolant_temp(AirStrucPtr ac, int k)
{	if (!bob_cool_on() || !ac) return -1.f;
	BobCool* e = bob_cool_find(ac->uniqueID.count, false); if (!e || !e->leak[k & 1]) return -1.f; return e->T[k & 1]; }
static void bob_coolant_tick_ac(AirStrucPtr ac, int dt_cs)
{	if (!ac || ac->Status.size != AIRSTRUCSIZE || ac->Anim == NULL || ac->Status.deaded) return;
	if (ac->uniqueID.commsmove && ac != Persons2::PlayerSeenAC && ac != Persons2::PlayerGhostAC) return;
	const bool isplayer = (ac == Persons2::PlayerSeenAC);
	{
		static int nt = -1; static struct { int sec, eng, sev, shp; unsigned id; bool pl, done; float cs; } T[4];
		if (nt < 0) { nt = 0; const char* v = getenv("BOB_TEST_COOLANT");
			while (v && *v && nt < 4) { char who[32] = ""; int s = 0, en = 0, sv = 3; int n = 0;
				if (sscanf(v, "%d:%31[^:,]:%d:%d%n", &s, who, &en, &sv, &n) < 2) break;
				T[nt].sec = s; T[nt].eng = en ? 1 : 0; T[nt].sev = sv; T[nt].pl = !strcmp(who, "player"); T[nt].shp = (who[0] == 't') ? atoi(who + 1) : 0; T[nt].id = (T[nt].pl || T[nt].shp) ? 0 : (unsigned)strtoul(who, NULL, 0); nt++;
				v = strchr(v, ','); if (v) v++; } }
		for (int q = 0; q < nt; q++)
			if (!T[q].done && ((T[q].pl && isplayer) || (!T[q].pl && T[q].id && unsigned(ac->uniqueID.count) == T[q].id) || (T[q].shp && !T[q].id && !isplayer && ac->classtype && int(ac->classtype->visible) == T[q].shp && (T[q].id = unsigned(ac->uniqueID.count)) != 0)) && (T[q].cs += float(dt_cs)) >= T[q].sec * 100.f)
			{	T[q].done = true;
				if (!bob_cool_liquid(ac)) fprintf(stderr, "[coolant] test: id=0x%x type=%d is not liquid-cooled: ignored\n", (unsigned)ac->uniqueID.count, int(ac->classtype ? ac->classtype->visible : -1));
				else bob_cool_start(ac, T[q].eng, T[q].sev, "test hook"); } }
	BobCool* e = bob_cool_find(ac->uniqueID.count, false); if (!e) return;
	const float dt = float(dt_cs) * 0.01f; e->cs += float(dt_cs);
	float P = float(ac->fly.thrustpercent) * 0.01f; if (P < 0.f) P = 0.f; if (P > 1.f) P = 1.f;
	for (int k = 0; k < 2; k++) if (e->leak[k])
	{	UByte* dmg = bob_cool_eng(ac, k); if (!dmg) continue;
		const float rate = 1.f / (e->sev[k] == 1 ? 40.f : (e->sev[k] == 2 ? 20.f : 13.f));
		const bool wet = e->c[k] > 0.f && *dmg < 254;
		e->c[k] -= rate * dt; if (e->c[k] < 0.f) e->c[k] = 0.f;
		if (wet && getenv("BOB_COOLANT_NOVAPOUR") == NULL && (e->vap += float(dt_cs)) >= 4.f)
		{	e->vap = 0.f; Coords3D pp = ac->World;
			static int shp = -1; if (shp < 0) { const char* se = getenv("BOB_COOLANT_SHAPE"); shp = se ? atoi(se) : int(SMKPFF);	 }
			Trans_Obj.LaunchSmokePuff2(ac, pp, ShapeNum(shp), 0, 0, 0, 0, 300, 300, *mobileitem::currworld); }
		const float teq = 100.f + 160.f * (1.f - e->c[k]) * (0.2f + 0.8f * (*dmg >= 254 ? 0.f : P));
		e->T[k] += (teq - e->T[k]) * dt / 30.f;
		if (e->T[k] > 125.f && *dmg < 254)
		{	e->acc[k] += 0.015f * (e->T[k] - 125.f) * dt;
			while (e->acc[k] >= 1.f && *dmg < 254) { e->acc[k] -= 1.f; *dmg = UByte(*dmg + 1); } }
		if (*dmg >= 254 && !e->dead[k]) { e->dead[k] = 1;
			if (bob_cool_tr()) fprintf(stderr, "[coolant] SEIZED id=0x%x type=%d engine=%d %.0f s after the leak, T=%.0f alt %d m speed %d m/s state=SEIZED\n", (unsigned)ac->uniqueID.count,
				int(ac->classtype->visible), k, e->cs * 0.01f, double(e->T[k]), int(ac->World.Y / 100), int(ac->vel_ / 10)); }
		if (bob_cool_tr() && k == 0 && (e->tr += float(dt_cs)) >= 1000.f) { e->tr = 0.f;
			fprintf(stderr, "[coolant] t=%.0f id=0x%x type=%d engine=0 rate=%.3f/s quantity=%.2f T=%.0f power=%.2f dmg=%d\n", e->cs * 0.01f, (unsigned)ac->uniqueID.count,
				int(ac->classtype->visible), double(rate), double(e->c[0]), double(e->T[0]), double(P), int(*dmg)); } }
	const bool twin = ac->classtype && int(ac->classtype->visible) == int(ME110);
	const bool alldead = twin ? (e->dead[0] && e->dead[1]) : e->dead[0];
	float homekm = -1.f;
	if (ac->ai.homebase) { ItemBasePtr hb = ac->ai.homebase;
		if (hb) { const double dx = double(hb->World.X - ac->World.X), dz = double(hb->World.Z - ac->World.Z); homekm = float(sqrt(dx * dx + dz * dz) / 100000.0); } }
	if (twin && (e->dead[0] != e->dead[1]) && !isplayer && ac != Persons2::PlayerGhostAC && !e->twgo)
	{
		const int mc = int(ac->movecode); const char* how = "no way home found, flies on";
		e->twgo = 1;
		if (mc == AUTO_COMBAT && ac->ai.unfriendly) { ac->ai.manoeuvre = MANOEUVRE_GOHOME; ac->ai.ManStep = PHASE0; how = "MANOEUVRE_GOHOME"; }
		else if (ac->waypoint)
		{	int wk = 0; WayPointPtr w = ac->waypoint->FindWP(WPNAME_Landing); if (w) wk = 1;
			if (!w) { w = ac->waypoint->FindWP(WPNAME_EscDisperse); if (w) wk = 2; } if (!w) { w = ac->waypoint->FindWP(WPNAME_Egress); if (w) wk = 3; }
			if (w) { ac->BreakForm(); ac->waypoint = w; how = (wk == 1) ? "breaks formation, landing waypoint" : (wk == 2) ? "breaks formation, escort-disperse waypoint" : "breaks formation, egress waypoint";
				if (bob_cool_tr()) fprintf(stderr, "[coolant] twin waypoint chosen is %.1f km from the aircraft\n", sqrt(double(w->World.X - ac->World.X) * double(w->World.X - ac->World.X) + double(w->World.Z - ac->World.Z) * double(w->World.Z - ac->World.Z)) / 100000.0); } }
		if (bob_cool_tr()) fprintf(stderr, "[coolant] twin id=0x%x breaks off (movecode %d): %s\n", (unsigned)ac->uniqueID.count, mc, how);
	}
	if (twin && (e->dead[0] != e->dead[1]) && !isplayer && bob_cool_tr())
	{	if (!e->twlog) { e->twlog = 1; e->twt = 0.f; }
		if (e->twlog <= 5 && (e->twt -= float(dt_cs)) <= 0.f)
		{	e->twt = 1500.f;
			fprintf(stderr, "[coolant] twin id=0x%x one engine seized (%d/%d): t+%d s movecode %d manoeuvre %d, %.1f km from base, alt %d m, speed %d m/s\n", (unsigned)ac->uniqueID.count,
				int(e->dead[0]), int(e->dead[1]), (e->twlog - 1) * 15, int(ac->movecode), int(ac->ai.manoeuvre), double(homekm), int(ac->World.Y / 100), int(ac->vel_ / 10));
			if (ac->waypoint) fprintf(stderr, "[coolant]   twin id=0x%x current waypoint %.1f km away, hdg %d deg, formation leader %s\n", (unsigned)ac->uniqueID.count,
				sqrt(double(ac->waypoint->World.X - ac->World.X) * double(ac->waypoint->World.X - ac->World.X) + double(ac->waypoint->World.Z - ac->World.Z) * double(ac->waypoint->World.Z - ac->World.Z)) / 100000.0,
				int(double(ac->hdg) * 360.0 / 65536.0), ac->fly.leadflight ? "yes (still in formation)" : "none");
			e->twlog++; } }
	if (e->bailing && (e->bailt -= float(dt_cs)) <= 0.f)
	{	e->bailing = 0;
		AircraftAnimData* ad = (AircraftAnimData*)ac->Anim;
		if (ad->CANOPY != BS_DEAD) ad->CANOPY = BS_DEAD;
		Trans_Obj.LaunchParachute(ac, ac->World, 0, *mobileitem::currworld);
		if (bob_cool_tr()) fprintf(stderr, "[coolant] id=0x%x BAILED OUT: ejected=%d alt %d m; the empty aircraft glides down\n", (unsigned)ac->uniqueID.count, int(ac->weap.Ejected), int(ac->World.Y / 100));
		ac->BreakForm(); Manual_Pilot.DeathSequenceOverrideDiary(ac, AUTO_DEATHGLIDE); }
	if (alldead && !e->glided && !isplayer && ac != Persons2::PlayerGhostAC)
	{	const int mc = int(ac->movecode);
		if (mc == AUTO_COMBAT || mc == AUTO_FOLLOWWP || mc == AUTO_BOMB || mc == AUTO_COVER || mc == AUTO_FOLLOWTHELEADER)
		{	e->glided = 1;
			UByte at = 0; const SLong gl = Land_Scape.GetGroundLevel(ac, &at, true);
			const float agl = float(ac->World.Y - gl) / 100.f;
			const bool sea = (at == AT_sea);
			const bool home = !sea && homekm >= 0.f && homekm < 40.f;
			const bool bail = !ac->fly.numinsag && !home && agl >= 150.f && SHAPESTUFF.GetShapePtr(ac->shape)->AnimDataSize == AIRCRAFTANIM && !ac->weap.Ejected;
			if (bob_cool_tr()) fprintf(stderr, "[coolant] id=0x%x type=%d dead engine: movecode %d, alt %d m, %.0f m above ground, %s, %.1f km from base -> %s\n", (unsigned)ac->uniqueID.count,
				int(ac->classtype->visible), mc, int(ac->World.Y / 100), double(agl), sea ? "over the sea" : "over land", double(homekm), bail ? "BAIL OUT" : "forced-landing glide");
			ac->BreakForm();
			if (bail) { e->bailing = 1; e->bailt = 150.f; Trans_Obj.LaunchCanopyEject(ac, *mobileitem::currworld);
				if (ac->weap.Ejected) { e->bailing = 0;
					if (bob_cool_tr()) fprintf(stderr, "[coolant] id=0x%x BAILED OUT at once (canopy jettison launched the parachute): ejected=%d alt %d m; the empty aircraft glides down\n", (unsigned)ac->uniqueID.count, int(ac->weap.Ejected), int(ac->World.Y / 100));
					Manual_Pilot.DeathSequenceOverrideDiary(ac, AUTO_DEATHGLIDE); } }
			else if (ac->fly.numinsag) ac->SAGDeathSequenceOverride(AUTOSAG_DEATHGLIDE);
			else Manual_Pilot.DeathSequenceOverrideDiary(ac, AUTO_DEATHGLIDE); } } }
void bob_coolant_tick_all(int dt_cs, MobileItemPtr head)
{	if (!bob_cool_on()) return;
	for (AirStrucPtr ac = AirStrucPtr(head); ac; ac = AirStrucPtr(ac->nextmobile)) bob_coolant_tick_ac(ac, dt_cs); }
#include "BOB_CTRLDMG.INC"
#endif

#if BOB_LINUX
#include <map>
extern "C" {
int g_sortie_gen = 0;
int g_sortie_day[4] = {0,0,0,0};
int g_sortie_mult = 0;
void bob_hist_datestr(char*);
void bob_flight_close_request(int);
void bob_sortie_begin(int pack, int sq);
void bob_sortie_end(void);
void bob_sortie_report(void);
void bob_sortie_books(int* date_time, int* raf2, int* lw6);
}
enum { SORT_N = 9 };
static const char* const sortie_name[SORT_N] = { "spit","hurr","bf109","bf110","ju87","do17","ju88","he111","other" };
static int sortie_slot(AirStrucPtr a)
{	if (!a || !a->classtype) return 8;
	switch ((int)a->classtype->planetext) {
	case PT_SPIT_A: case PT_SPIT_B: return 0;
	case PT_HURR_A: case PT_HURR_B: return 1;
	case PT_ME109: return 2;
	case PT_ME110: return 3;
	case PT_JU87: return 4;
	case PT_DO17: return 5;
	case PT_JU88: return 6;
	case PT_HE111: return 7;
	}
	return 8;
}
static struct SortieState {
	int myHit, myFired; bool active, closing, engaged; double firstEngaged, lastEngaged; unsigned long flight[16]; int nflight; int n, pack, sq, day; double simt, firstContact, lastNear; long cyc; bool contact; double nearPrev, nearPrevT; bool nearClosing; double minNear;
	int lost[SORT_N], fired[SORT_N], hits[SORT_N][SORT_N], seat, nat;
	int bkRaf[2], bkLw[6]; int startTime; const char* why; bool reported; char line[1500];
	std::map<unsigned long,int> seen;
	std::map<unsigned long,std::pair<double,int> > lastHit;
} SS;
struct SortieHitX { int kind, dmt, shSlot, shNat, win; double dist; unsigned long shId; int nHits, nFriendly; };
extern "C" { int bob_death_via = 0; }
struct SortieDeathX { int near_slot, near_nat; double near_m; int via, mc, glSlot, glNat; double agl, spd, fuel, glDist; };
static std::map<unsigned long,SortieHitX> g_sortieHitX;
static std::map<unsigned long,SortieDeathX> g_sortieDeathX;
static std::map<unsigned long,int> g_sortieSelfHit;
static const char* sortie_mc_name(int mc)
{	switch (mc) { case AUTO_NOPPILOT: return "nopilot"; case AUTO_SPIRAL2GROUND: return "spiral"; case AUTO_DEATHSEQUENCE: return "deathseq"; case AUTO_DEATHGLIDE: return "bailout_glide";
	case AUTO_CRASHSKID: return "crashskid"; case AUTO_CRASHROLL: return "crashroll"; case AUTO_CRASHONEWHEEL: return "crash1wheel"; case AUTO_CRASHNOSE: return "crashnose";
	case AUTO_CRASHFLIP: return "crashflip"; case AUTO_CRASHTUMBLE: return "crashtumble"; case AUTO_HITWATER: return "hitwater"; default: return "other"; } }
static bool sortie_inflight(AirStrucPtr a) { for (int i = 0; i < SS.nflight; i++) if (SS.flight[i] == (unsigned long)a->uniqueID.count) return true; return false; }
static int sortie_daycount = 0, sortie_dayval = -1;
extern "C" int bob_sortie_daycap_reached(void)
{	const char* e = getenv("BOB_CAMPFLY_CHAIN"); if (!e) return 0;
	int dt[2], raf[2], lw[6]; bob_sortie_books(dt, raf, lw);
	if (dt[0] != sortie_dayval) { sortie_dayval = dt[0]; sortie_daycount = 0; }
	return sortie_daycount >= atoi(e);
}
extern "C" void bob_sortie_begin(int pack, int sq)
{	static int total = 0;
	memset(SS.lost, 0, sizeof SS.lost); memset(SS.fired, 0, sizeof SS.fired); memset(SS.hits, 0, sizeof SS.hits);
	g_sortieDeathX.clear(); g_sortieSelfHit.clear(); SS.seen.clear(); SS.lastHit.clear(); SS.engaged = false; SS.myHit = SS.myFired = 0; SS.firstEngaged = -1; SS.lastEngaged = 0; SS.nflight = 0; SS.simt = 0; SS.cyc = 0; SS.contact = false; SS.firstContact = -1; SS.lastNear = 0; SS.nearPrev = 1e30; SS.nearPrevT = 0; SS.nearClosing = false; SS.minNear = 1e30; SS.closing = false; SS.why = "?";
	SS.n = ++total; SS.pack = pack; SS.sq = sq; SS.seat = 8; SS.nat = 0; { int dt[2], raf[2], lw[6]; bob_sortie_books(dt, raf, lw); SS.startTime = dt[1]; }
	(void)bob_sortie_daycap_reached(); sortie_daycount++;
	{ int dt[2]; bob_sortie_books(dt, SS.bkRaf, SS.bkLw); }
	g_sortie_gen++;
	const char* m = getenv("BOB_SORTIE_MULT"); g_sortie_mult = m ? atoi(m) : 8;
	SS.active = true;
}
static void sortie_scan(AirStrucPtr me, bool final_)
{	const double nearM = 25000.0, farM = 30000.0; double best = 1e30; bool anyDeadMe = false;
	for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile) {
		AirStrucPtr o = AirStrucPtr(m);
		if (o->Status.size != AIRSTRUCSIZE) continue;
		int& st = SS.seen[(unsigned long)o->uniqueID.count];
		int slot = sortie_slot(o);
		if (!(st & 0x200)) st |= 0x200 | slot;
		bool dead = o->Status.deaded || o->Status.deadtime;
		if (dead && !(st & 0x100)) { st |= 0x100; SS.lost[slot]++;
			if (getenv("BOB_TRACE_SORTIE_DEATH")) {
				std::map<unsigned long,std::pair<double,int> >::iterator lh = SS.lastHit.find((unsigned long)o->uniqueID.count);
				double dd = -1; if (me) { const double dx = double(o->World.X - me->World.X), dy = double(o->World.Y - me->World.Y), dz = double(o->World.Z - me->World.Z); dd = sqrt(dx*dx + dy*dy + dz*dz) * 0.01; }
				fprintf(stderr, "[sortie-d] n=%d t=%.0f %s nat=%d alt=%.0f seatdist=%.0f deaded=%d deadtime=%d inflight=%d lasthit_ago=%.0f by=%s\n", SS.n, SS.simt, sortie_name[slot], (int)o->nationality, o->World.Y * 0.01, dd, (int)o->Status.deaded, (int)o->Status.deadtime, sortie_inflight(o) ? 1 : 0,
					lh != SS.lastHit.end() ? SS.simt - lh->second.first : -1.0, lh != SS.lastHit.end() ? sortie_name[lh->second.second] : "none");
				{
					std::map<unsigned long,SortieHitX>::iterator hx = g_sortieHitX.find((unsigned long)o->uniqueID.count);
					std::map<unsigned long,SortieDeathX>::iterator dx2 = g_sortieDeathX.find((unsigned long)o->uniqueID.count);
					fprintf(stderr, "[sortie-dx] n=%d t=%.0f id=%lx %s nat=%d via=%d selfhits=%d mech=%s agl=%.0f spd=%.0f fuel=%.0f hit_kind=%s dmt=%d shooter=%s shnat=%d shdist=%.0f near=%s nearnat=%d nearm=%.0f hit_win=%d nhits=%d nfriendly=%d gl_by=%s glnat=%d\n", SS.n, SS.simt, (unsigned long)o->uniqueID.count, sortie_name[slot], (int)o->nationality,
						dx2 != g_sortieDeathX.end() ? dx2->second.via : -1, g_sortieSelfHit.count((unsigned long)o->uniqueID.count) ? g_sortieSelfHit[(unsigned long)o->uniqueID.count] : 0,
						dx2 != g_sortieDeathX.end() ? sortie_mc_name(dx2->second.mc) : "unseen", dx2 != g_sortieDeathX.end() ? dx2->second.agl : -1.0, dx2 != g_sortieDeathX.end() ? dx2->second.spd : -1.0, dx2 != g_sortieDeathX.end() ? dx2->second.fuel : -1.0,
						hx == g_sortieHitX.end() ? "none" : hx->second.kind == 1 ? "bullet" : "contact", hx == g_sortieHitX.end() ? -1 : hx->second.dmt, hx == g_sortieHitX.end() ? "none" : sortie_name[hx->second.shSlot], hx == g_sortieHitX.end() ? -1 : hx->second.shNat, hx == g_sortieHitX.end() ? -1.0 : hx->second.dist,
						(dx2 != g_sortieDeathX.end() && dx2->second.near_slot >= 0) ? sortie_name[dx2->second.near_slot] : "none", dx2 != g_sortieDeathX.end() ? dx2->second.near_nat : -1, dx2 != g_sortieDeathX.end() ? dx2->second.near_m : -1.0,
						hx == g_sortieHitX.end() ? 0 : hx->second.win, hx == g_sortieHitX.end() ? 0 : hx->second.nHits, hx == g_sortieHitX.end() ? 0 : hx->second.nFriendly, dx2 != g_sortieDeathX.end() ? (dx2->second.glSlot < 0 ? "none" : sortie_name[dx2->second.glSlot]) : "?", dx2 != g_sortieDeathX.end() ? dx2->second.glNat : -1); } } }
		if (o == me && dead) anyDeadMe = true;
		if (!dead && me && o->nationality != me->nationality && o->World.Y > 30000) {
			const double dx = double(o->World.X - me->World.X), dy = double(o->World.Y - me->World.Y), dz = double(o->World.Z - me->World.Z);
			const double d = sqrt(dx*dx + dy*dy + dz*dz) * 0.01;
			if (d < best) best = d;
		}
	}
	if (final_ || !me) return;
	static const bool s_oldClose = getenv("BOB_SORTIE_OLDCLOSE") != NULL;
	if (!s_oldClose)
		for (MobileItemPtr m = mobileitem::GetSAGList(); m; m = m->nextmobile) {
			AirStrucPtr o = AirStrucPtr(m);
			if (o->Status.deadtime || o->nationality == me->nationality || o->World.Y <= 30000) continue;
			const double dx = double(o->World.X - me->World.X), dy = double(o->World.Y - me->World.Y), dz = double(o->World.Z - me->World.Z);
			const double d = sqrt(dx*dx + dy*dy + dz*dz) * 0.01;
			if (d < best) best = d;
		}
	if (getenv("BOB_SORTIE_TRACE") && ((int)SS.simt % 10) == 0) {
		int nf = 0, nh = 0; double nd = 1e30, nalt = 0; int nid = 0; for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile) { AirStrucPtr o = AirStrucPtr(m); if (o->Status.size != AIRSTRUCSIZE || o->Status.deaded || o->Status.deadtime) continue; if (o->nationality == me->nationality) nf++; else { nh++; const double dx = double(o->World.X - me->World.X), dy = double(o->World.Y - me->World.Y), dz = double(o->World.Z - me->World.Z); const double d = sqrt(dx*dx + dy*dy + dz*dz) * 0.01; if (d < nd) { nd = d; nalt = o->World.Y * 0.01; nid = (int)o->uniqueID.count; } } }
		if (getenv("BOB_SORTIE_TRACE")[0] == '2' && (int)SS.simt % 60 == 0) for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile) { AirStrucPtr o = AirStrucPtr(m); if (o->Status.size != AIRSTRUCSIZE) continue; const double dx = double(o->World.X - me->World.X), dy = double(o->World.Y - me->World.Y), dz = double(o->World.Z - me->World.Z); const double d = sqrt(dx*dx + dy*dy + dz*dz) * 0.01; if (d < 60000 || (getenv("BOB_SORTIE_TRACE")[1] == '3' && o->World.Y > 30000)) fprintf(stderr, "[sortie-n] id=%d %s nat=%d d=%.0f alt=%.0f dead=%d/%d mc=%d%s\n", (int)o->uniqueID.count, sortie_name[sortie_slot(o)], (int)o->nationality, d, o->World.Y * 0.01, (int)o->Status.deaded, (int)o->Status.deadtime, (int)o->movecode, o == me ? " ME" : ""); }
		double sd = 1e30, salt = 0; int sid = 0, sn = 0, sx = 0, ns = 0;
		for (MobileItemPtr m = mobileitem::GetSAGList(); m; m = m->nextmobile) { AirStrucPtr o = AirStrucPtr(m); if (o->Status.deadtime || o->nationality == me->nationality) continue; ns++;
			const double dx = double(o->World.X - me->World.X), dy = double(o->World.Y - me->World.Y), dz = double(o->World.Z - me->World.Z); const double d = sqrt(dx*dx + dy*dy + dz*dz) * 0.01;
			if (d < sd) { sd = d; salt = o->World.Y * 0.01; sid = (int)o->uniqueID.count; sn = (int)o->fly.numinsag; sx = o->fly.expandedsag ? 1 : 0; } }
		const int unf = (me->ai.unfriendly) ? (int)me->ai.unfriendly->uniqueID.count : -1;
		fprintf(stderr, "[sortie-t] t=%.0f nat=%d friends=%d hostiles=%d nearest_hostile_airborne=%.0f m nearest_any=%.0f m (id=%d alt=%.0f) me_alt=%.0f movecode=%d hostile_sags=%d nearest_sag=%.0f m (id=%d alt=%.0f n=%d exp=%d) unf=%d manoeuvre=%d\n", SS.simt, (int)me->nationality, nf, nh, best < 1e29 ? best : -1.0, nd, nid, nalt, me->World.Y * 0.01, (int)me->movecode, ns, sd < 1e29 ? sd : -1.0, sid, salt, sn, sx, unf, (int)me->ai.manoeuvre);
	}
	if (SS.simt - SS.nearPrevT >= 60.0) { SS.nearClosing = best < 1e29 && best < SS.nearPrev - 2000.0; SS.nearPrev = best; SS.nearPrevT = SS.simt; }
	if (best < SS.minNear) SS.minNear = best;
	if (best < nearM && !SS.contact) { SS.contact = true; SS.firstContact = SS.simt; }
	if (best < farM) SS.lastNear = SS.simt;
	const char* e;
	double cap = ((e = getenv("BOB_SORTIE_MIN")) ? atof(e) : 25.0) * 60.0;
	double noc = ((e = getenv("BOB_SORTIE_NOCONTACT")) ? atof(e) : 15.0) * 60.0;
	double gap = (e = getenv("BOB_SORTIE_GAP")) ? atof(e) : 120.0;
	static double deadSince = -1; if (anyDeadMe) { if (deadSince < 0) deadSince = SS.simt; } else deadSince = -1;
	const char* why = NULL;
	if (anyDeadMe && SS.simt - deadSince >= 5.0) why = "player_down";
	else if (!s_oldClose && SS.simt >= (SS.contact ? (SS.firstContact + 600.0 > cap ? (SS.firstContact + 600.0 < 2.0 * cap ? SS.firstContact + 600.0 : 2.0 * cap) : cap) : cap)) why = "time_cap";
	else if (s_oldClose && SS.simt >= cap) why = "time_cap";
	else if (!s_oldClose && !SS.contact && SS.nearClosing && SS.simt >= noc) why = NULL;
	else if (s_oldClose && !SS.engaged && SS.simt >= noc) why = "no_contact";
	else if (s_oldClose && SS.engaged && SS.simt - SS.lastEngaged >= gap && SS.simt >= 300.0) why = "fight_over";
	else if (!s_oldClose && !SS.contact && SS.simt >= noc) why = "no_contact";
	else if (!s_oldClose && SS.contact && SS.simt - (SS.lastNear > SS.lastEngaged ? SS.lastNear : SS.lastEngaged) >= gap && SS.simt >= 300.0) why = "fight_over";
	if (why) { SS.why = why; SS.closing = true; g_sortie_mult = 0; bob_flight_close_request(1 ); }
}
extern "C" void bob_sortie_tick(AirStrucPtr me)
{	if (!SS.active || SS.closing) return;
	SS.simt += Timer_Code.FRAMETIME * 0.01;
	if (++SS.cyc % 25) return;
	if (SS.seat == 8 && me) { SS.seat = sortie_slot(me); SS.nat = (int)me->nationality;
		for (MobileItemPtr m = mobileitem::GetACList(); m && SS.nflight < 16; m = m->nextmobile) { AirStrucPtr o = AirStrucPtr(m); if (o->Status.size != AIRSTRUCSIZE || o->nationality != me->nationality) continue;
			const double dx = double(o->World.X - me->World.X), dy = double(o->World.Y - me->World.Y), dz = double(o->World.Z - me->World.Z); if (sqrt(dx*dx + dy*dy + dz*dz) * 0.01 < 5000.0) SS.flight[SS.nflight++] = (unsigned long)o->uniqueID.count; } }
	sortie_scan(me, false);
}
extern "C" void bob_sortie_death_note(AirStrucPtr a, int mc)
{	if (!SS.active || !a || a->Status.size != AIRSTRUCSIZE) return;
	SortieDeathX d; d.via = bob_death_via; bob_death_via = 0; d.mc = mc; d.agl = double(a->World.Y - Land_Scape.GetGroundLevel(a)) * 0.01; d.spd = double(a->vel_) * 0.001;
	d.fuel = 0; for (int i = 0; i < 4; i++) d.fuel += double(a->fly.fuel_content[i]) * 1e-5;
	d.glSlot = -1; d.glNat = -1; d.glDist = -1; d.near_slot = -1; d.near_nat = -1; d.near_m = -1;
	for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile) { AirStrucPtr o = AirStrucPtr(m); if (o == a || o->Status.size != AIRSTRUCSIZE) continue;
		const double ex = double(o->World.X - a->World.X), ey = double(o->World.Y - a->World.Y), ez = double(o->World.Z - a->World.Z), em = sqrt(ex*ex + ey*ey + ez*ez) * 0.01;
		if (em < 100.0 && (d.near_m < 0 || em < d.near_m)) { d.near_m = em; d.near_slot = sortie_slot(o); d.near_nat = (int)o->nationality; } }
	if (a->lasthitter.count) { ItemPtr h = (ItemPtr)Persons2::ConvertPtrUID((UniqueID)a->lasthitter.count);
		if (h && h->Status.size == AIRSTRUCSIZE) { d.glSlot = sortie_slot(AirStrucPtr(h)); d.glNat = (int)AirStrucPtr(h)->nationality; } }
	g_sortieDeathX[(unsigned long)a->uniqueID.count] = d;
}
void bob_fai_hit(AirStrucPtr trg, ItemPtr shooter);
extern "C" void bob_sortie_hit(AirStrucPtr trg, ItemPtr shooter, int kind, int dmt)
{	if (!trg || trg->Status.size != AIRSTRUCSIZE) return;
	bob_fai_hit(trg, shooter);
	if (shooter == (ItemPtr)trg) { g_sortieSelfHit[(unsigned long)trg->uniqueID.count]++; }
	else {	SortieHitX& x = g_sortieHitX[(unsigned long)trg->uniqueID.count]; x.kind = kind; x.dmt = dmt; x.shSlot = 8; x.shNat = -1; x.dist = -1; x.shId = 0;
		if (shooter && shooter->Status.size == AIRSTRUCSIZE) { AirStrucPtr s = AirStrucPtr(shooter); x.shSlot = sortie_slot(s); x.shNat = (int)s->nationality; x.shId = (unsigned long)s->uniqueID.count;
			const double ddx = double(s->World.X - trg->World.X), ddy = double(s->World.Y - trg->World.Y), ddz = double(s->World.Z - trg->World.Z); x.dist = sqrt(ddx*ddx + ddy*ddy + ddz*ddz) * 0.01; }
		x.win = SS.active ? SS.n : -SS.n; x.nHits++; if (x.shNat == (int)trg->nationality) x.nFriendly++; }
	if (!SS.active) return;
	int by = (shooter && shooter->Status.size == AIRSTRUCSIZE) ? sortie_slot(AirStrucPtr(shooter)) : 8;
	if (getenv("BOB_SORTIE_TRACE")) fprintf(stderr, "[sortie-h] t=%.1f shooter=%d(%s) nat=%d -> target=%d(%s) nat=%d\n", SS.simt, shooter ? (int)((AirStrucPtr)shooter)->uniqueID.count : -1, sortie_name[by], shooter ? (int)((AirStrucPtr)shooter)->nationality : -1, (int)trg->uniqueID.count, sortie_name[sortie_slot(trg)], (int)trg->nationality);
	SS.hits[by][sortie_slot(trg)]++;
	if (shooter != (ItemPtr)trg) SS.lastHit[(unsigned long)trg->uniqueID.count] = std::make_pair(SS.simt, by);
	const bool mine = sortie_inflight(trg) || (shooter && shooter->Status.size == AIRSTRUCSIZE && sortie_inflight(AirStrucPtr(shooter)));
	if (mine) SS.myHit++;
	static const bool s_oldClose = getenv("BOB_SORTIE_OLDCLOSE") != NULL;
	if (!s_oldClose && !mine) {
		AirStrucPtr me = Persons2::PlayerSeenAC; if (!me) return;
		const double dx = double(trg->World.X - me->World.X), dy = double(trg->World.Y - me->World.Y), dz = double(trg->World.Z - me->World.Z);
		if (sqrt(dx*dx + dy*dy + dz*dz) * 0.01 >= 30000.0) return; }
	if (!SS.contact) { SS.contact = true; SS.firstContact = SS.simt; }
	SS.lastNear = SS.simt;
	if (!SS.engaged) { SS.engaged = true; SS.firstEngaged = SS.simt; } SS.lastEngaged = SS.simt;
}
extern "C" void bob_sortie_fire(AirStrucPtr a)
{	if (!SS.active) return; SS.fired[sortie_slot(a)]++;
	const bool mine = sortie_inflight(a); if (mine) SS.myFired++;
	static const bool s_oldClose = getenv("BOB_SORTIE_OLDCLOSE") != NULL;
	if (!s_oldClose && !mine) {
		AirStrucPtr me = Persons2::PlayerSeenAC; if (!me) return;
		const double dx = double(a->World.X - me->World.X), dy = double(a->World.Y - me->World.Y), dz = double(a->World.Z - me->World.Z);
		if (sqrt(dx*dx + dy*dy + dz*dz) * 0.01 >= 30000.0) return; }
	if (!SS.engaged) { SS.engaged = true; SS.firstEngaged = SS.simt; } SS.lastEngaged = SS.simt; }
extern "C" void bob_sortie_end(void)
{	if (!SS.active) return;
	sortie_scan(Persons2::PlayerSeenAC, true);
	SS.active = false; g_sortie_mult = 0;
	g_sortie_day[0]++; for (int i = 0; i < SORT_N; i++) g_sortie_day[i < 2 ? 1 : 2] += (i < 8) ? SS.lost[i] : 0;
	char d[16]; bob_hist_datestr(d);
	char lost[200] = "", fired[200] = "", hits[600] = ""; int l = 0;
	for (int i = 0; i < SORT_N; i++) if (SS.lost[i]) l += snprintf(lost + l, sizeof lost - l, "%s:%d,", sortie_name[i], SS.lost[i]);
	l = 0; for (int i = 0; i < SORT_N; i++) if (SS.fired[i]) l += snprintf(fired + l, sizeof fired - l, "%s:%d,", sortie_name[i], SS.fired[i]);
	l = 0; for (int i = 0; i < SORT_N; i++) for (int j = 0; j < SORT_N; j++) if (SS.hits[i][j] && l < 500) l += snprintf(hits + l, sizeof hits - l, "%s>%s:%d,", sortie_name[i], sortie_name[j], SS.hits[i][j]);
	snprintf(SS.line, sizeof SS.line, "[sortie] n=%d date=%s t=%02d:%02d side=%s pack=%d sq=%d seat=%s simmin=%.1f end=%s contact=%d first_contact_s=%.0f engaged=%d first_engaged_s=%.0f my_fired=%d my_hits=%d lost=%s fired=%s hits=%s min_hostile_m=%.0f",
		SS.n, d, SS.startTime / 3600, (SS.startTime / 60) % 60, SS.nat == (int)NAT_LUF ? "LW" : "RAF", SS.pack, SS.sq, sortie_name[SS.seat],
		SS.simt / 60.0, SS.closing ? SS.why : "closed", SS.contact ? 1 : 0, SS.firstContact, SS.engaged ? 1 : 0, SS.firstEngaged, SS.myFired, SS.myHit, lost, fired, hits, SS.minNear < 1e29 ? SS.minNear : -1.0);
	SS.reported = false;
}
extern "C" void bob_sortie_report(void)
{	if (SS.reported || SS.active || !SS.line[0]) return;
	SS.reported = true;
	int dt[2], raf[2], lw[6]; bob_sortie_books(dt, raf, lw);
	int br = 0, bl = 0;
	for (int i = 0; i < 2; i++) br += raf[i] - SS.bkRaf[i];
	for (int i = 0; i < 6; i++) bl += lw[i] - SS.bkLw[i];
	fprintf(stderr, "%s booked_raf=%d booked_lw=%d\n", SS.line, br, bl);
	fflush(stderr);
}
#endif

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <map>
#include <vector>
#include <algorithm>
#include <cmath>
#include <cstdlib>
#include <cstdio>
#include "FIGHTAI_BOBSHIM0.INC"
float bdg_g_limit(AirStrucPtr);
bool bdg_tact_path_on(int); bool bdg_tact_burnt(AirStrucPtr, int); int bdg_tact_choose(AirStrucPtr, int, const char**);
extern long bdg_simtime_cs;
int bob_fai_cd_query(AirStrucPtr a, int* man, float* fear, float* thr, double* elev, double* ail);
namespace fai {

struct V3 { double x, y, z; };
static inline V3 v3(double x, double y, double z) { V3 r = { x, y, z }; return r; }
static inline V3 add(V3 a, V3 b) { return v3(a.x + b.x, a.y + b.y, a.z + b.z); }
static inline V3 sub(V3 a, V3 b) { return v3(a.x - b.x, a.y - b.y, a.z - b.z); }
static inline V3 mul(V3 a, double k) { return v3(a.x * k, a.y * k, a.z * k); }
static inline double dot(V3 a, V3 b) { return a.x * b.x + a.y * b.y + a.z * b.z; }
static inline V3 cross(V3 a, V3 b) { return v3(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x); }
static inline double len(V3 a) { return sqrt(dot(a, a)); }
static inline V3 unit(V3 a) { const double l = len(a); return l > 1e-12 ? mul(a, 1.0 / l) : v3(1, 0, 0); }
static inline V3 lerp(V3 a, V3 b, double k) { return add(a, mul(sub(b, a), k)); }
static const double TICK = 0.03, G0 = 9.80665, R2D = 57.29577951;

static V3 pos_of(AirStrucPtr a) { return v3(a->World.X * 0.01, a->World.Z * 0.01, a->World.Y * 0.01); }
static V3 vel_of(AirStrucPtr a) { return v3(a->vel_x * 1e-4, a->vel_z * 1e-4, a->vel_y * 1e-4); }
static V3 enu(const FCRD& c) { return v3(c.x, c.z, c.y); }
static void set_enu(FCRD& c, V3 v) { c.x = v.x; c.z = v.y; c.y = v.z; }

struct Body { V3 f, u, r; };
static Body body_of(AirStrucPtr a)
{	Body b; const FORI& o = a->fly.pModel->Ori; b.f = unit(enu(o.z)); b.u = unit(enu(o.y)); b.r = unit(cross(b.f, b.u)); return b; }
static V3 to_body(const Body& b, V3 w) { return v3(dot(w, b.f), -dot(w, b.r), dot(w, b.u)); }

static void rotate(V3& v, V3 k, double a)
{	const double c = cos(a), s = sin(a); v = add(add(mul(v, c), mul(cross(k, v), s)), mul(k, dot(k, v) * (1.0 - c))); }
static void rotate_ori(AirStrucPtr a, V3 k, double ang)
{	FORI& o = a->fly.pModel->Ori; V3 x = enu(o.x), y = enu(o.y), z = enu(o.z);
	rotate(x, k, ang); rotate(y, k, ang); rotate(z, k, ang); set_enu(o.x, x); set_enu(o.y, y); set_enu(o.z, z); }
static double g_incPitch = 0.0;
static void increment(AirStrucPtr a, double dyaw_deg, double dpitch_deg)
{	static const bool s_off = getenv("BOB_FAI_NOINC") != 0; if (s_off) return;
	g_incPitch += dpitch_deg;
	auto on = [](const char* k) { const char* v = getenv(k); return v && strcmp(v, "0"); };
	static const bool s_world = on("BOB_FAI_INC_WORLD"), s_mirror = on("BOB_FAI_INC_MIRRORYAW");
	if (s_mirror) dyaw_deg = -dyaw_deg;
	if (s_world)
	{	if (dyaw_deg != 0.0) rotate_ori(a, v3(0, 0, 1), dyaw_deg / R2D);
		if (dpitch_deg != 0.0) { const Body b = body_of(a); V3 h = cross(b.f, v3(0, 0, 1)); if (len(h) < 1e-6) h = b.r; rotate_ori(a, unit(h), dpitch_deg / R2D); }
		return; }
	if (dyaw_deg != 0.0) { const Body b = body_of(a); rotate_ori(a, b.u, dyaw_deg / R2D); }
	if (dpitch_deg != 0.0) { const Body b = body_of(a); rotate_ori(a, b.r, dpitch_deg / R2D); } }

static double bank_deg(AirStrucPtr a) { return double(SWord(a->roll)) * (180.0 / 32768.0); }
static double pitch_deg(AirStrucPtr a) { return double(SWord(a->pitch)) * (180.0 / 32768.0); }
static double aoa_wing_deg(AirStrucPtr a)
{	const PMODEL m = a->fly.pModel;
	return R2D * 0.25 * (AngleSign(m->MainPlaneList->aoa[0][0]) + AngleSign(m->MainPlaneList->aoa[0][1]) + AngleSign(m->MainPlaneList->aoa[1][0]) + AngleSign(m->MainPlaneList->aoa[1][1])); }
static double aoa_deg(AirStrucPtr a)
{	const Body b = body_of(a); const V3 v = vel_of(a); return R2D * atan2(-dot(v, b.u), dot(v, b.f)); }
static double aoa_crit_deg(AirStrucPtr a) { return R2D * a->fly.pModel->MainPlaneList->ACMmaxaoa; }
static double overload(AirStrucPtr a) { const PMODEL m = a->fly.pModel; return m->Mass > 0 ? m->NettForce.y / (m->Mass * GRAVITY) : 1.0; }
static bool g_wyResOn = false; static double g_wyRes = 0.0;
static V3 wref(AirStrucPtr a) { const PMODEL m = a->fly.pModel; return v3(-100.0 * m->RotVel.z, g_wyResOn ? g_wyRes : -100.0 * m->RotVel.x, -100.0 * m->RotVel.y); }
static bool coarse_on() { static const int v = (getenv("BOB_FAI_COARSE_AGL") && getenv("BOB_FAI_COARSE_AGL")[0] == '0') ? 0 : 1; return v != 0; }
static double coarse_margin() { static const double m = getenv("BOB_FAI_COARSE_MARGIN_M") ? atof(getenv("BOB_FAI_COARSE_MARGIN_M")) : 15.0; return m; }
static double raw_ground_m(const COORDS3D& c0) { COORDS3D c = c0; c.Y = 0; UByte at = 0xFF; const int g = Land_Scape.GetGroundLevel(c, &at); return at == 0xFF ? 0.0 : g * 0.01; }
static double ground_xz(long x, long z, const void* who)
{	COORDS3D c; c.X = x; c.Y = 0; c.Z = z;
	if (coarse_on())
	{	const int hm = bob_coarse_ground_cm(x, z);
		if (hm >= 0)
		{	const double cg = hm > 0 ? hm * 0.01 + coarse_margin() : 0.0;
			static const bool tr = getenv("BOB_TRACE_COARSE_AGL") != 0;
			if (tr && who)
			{	static const void* ids[128]; static long ticks[128], bad[128]; static int n = 0; static long calls = 0;
				int k = 0; while (k < n && ids[k] != who) k++;
				if (k == n && n < 128) { ids[n] = who; ticks[n] = bad[n] = 0; n++; }
				if (k < 128) { ticks[k]++; if (raw_ground_m(c) == 0.0 && hm > 2000) bad[k]++; }
				if (++calls % 20000 == 0) { long t = 0, b = 0; for (int i = 0; i < n; i++) { t += ticks[i]; b += bad[i]; }
					fprintf(stderr, "[coarseagl] ai ticks %ld, raw 0 but coarse > 20 m: %ld (%d aircraft)", t, b, n);
					for (int i = 0; i < n && i < 24; i++) fprintf(stderr, " %ld/%ld", bad[i], ticks[i]);
					fprintf(stderr, "\n"); } }
			return cg; } }
	UByte at = 0xFF; const int g = Land_Scape.GetGroundLevel(c, &at);
	return at == 0xFF ? 0.0 : g * 0.01; }
static double agl(AirStrucPtr a)
{	return a->World.Y * 0.01 - ground_xz(a->World.X, a->World.Z, a); }
static double ground_m(double x, double y)
{	return ground_xz(long(x * 100.0), long(y * 100.0), 0); }
static double ray_hit(V3 a, V3 e)
{	const V3 d = v3(e.x - a.x, e.y - a.y, e.z - a.z); const double L = sqrt(d.x * d.x + d.y * d.y + d.z * d.z);
	const int n = int(L / 50.0) + 1;
	for (int i = 1; i <= n; i++) { const double t = double(i) / n; if (a.z + d.z * t < ground_m(a.x + d.x * t, a.y + d.y * t)) return t; }
	return -1.0; }
static double speed(AirStrucPtr a);
static double corner_ias(AirStrucPtr a)
{	const double mg = a->fly.pModel->MaxG, ng = mg <= 0 ? 7.0 : mg < 30.0 ? mg : mg / GRAVITY;
	return a->classtype->minvel * 1e-4 * sqrt(ng > 1.0 ? ng : 1.0); }
static double ias(AirStrucPtr a)
{
	double h = a->World.Y * 0.01; if (h < 0.0) h = 0.0; if (h > 11000.0) h = 11000.0;
	return speed(a) * sqrt(pow(1.0 - 2.25577e-5 * h, 4.2559)); }
static double fai_vmax(AirStrucPtr a) { return a->classtype->maxdivevel * 1e-4; }
static double energy(AirStrucPtr a) { const V3 v = vel_of(a); return G0 * a->World.Y * 0.01 + 0.5 * dot(v, v); }

struct Rng { unsigned s; double u(double a, double b) { s ^= s << 13; s ^= s >> 17; s ^= s << 5; return a + (b - a) * double(s & 0xFFFFFF) / 16777216.0; }
	int i(int a, int b) { return a + int(u(0.0, double(b - a + 1) - 1e-9)); } };

enum { M_NONE = 0, M_PULLUP = 2, M_TURN = 14, M_STALL = 20, M_ATTACK = 27, M_REJOIN = 53, M_GAIN = 57, M_EATTACK = 62, M_FOLLOW = 65, M_SPREAD = 74, M_COVER = 76, M_TERRAIN = 84, M_OVERSPEED = 86, M_FOLLOWME = 87, M_BRUN = 120, M_YSOUTH = 121, M_YNORTH = 122, M_BPASS = 130 };
enum { M_EDEF = 141 };

struct Pilot
{	bool init = false; Rng rng; double l2 = 0.0;
	double cCoeff = 0.0, constPower = 0.78;
	int Skill = 0, gunnery = 0, flying = 0, courage = 0, subSkill = 0; double convAI = 300.0, sp = 0.0, shootingPoint = 0.0, wanderRate = 0.02;
	std::vector<int> stack; int man = M_NONE; bool first = true; double mn_time = 0.0; int sub_count = 0; long tick = 0; double acc = 0.0;
	long holdIgn = 0;
	int tgt = -1; double bullTime = 1.0 / 800.0; int bRound = MAR_50; int bulletDelay = 0; int subman = 0, submanDelay = 0, lastSub = 0; bool lowNose = false;
	V3 wander = { 0, 0, 0 }, wanderNew = { 0, 0, 0 }, oldVe = { 1, 0, 0 };
	double elev = 0.0, ail = 0.0, rud = 0.0, power = 1.0, flaps = 0.0; int speedMode = 9; int tail = -1; V3 tailOffV = { 0, 0, 0 };
	int airClient = -1; V3 followOff = { 100, 0, 20 }, spread = { 0, 0, 0 }; int lastT = -1;
	double corrCoeff = 0.0, corrElev = 0.0, corrAile = 0.0;
	double danger = 0.0, oldDan = 0.0; int danger_id = -1; bool defending = false;
	double lastV = 0.0, fwdAcc = 0.0; bool lowE = false;
	bool fire = false; bool fireSet = false; bool brake = false;
	double lowTan = 0.0875;
	bool flewLast = false; long sf = 0, sjump = 0, sdiff = 0, shand = 0, srev = 0; int lastSign = 0, lastDir = 0; long sdither = 0, sframes2 = 0; double ailF = 0.0, elevF = 0.0, rudF = 0.0; int lastAil = 0, lastCmd = 0, lastAilD = 0;
	double elevO = 0.0, ailO = 0.0, rudO = 0.0;
	double qLp = 0.0, qRef = 0.0, qDamp = 0.0, eCapHi = 1.0, eCapLo = -1.0; bool qLpOk = false; double eOut = 0.0, limAoa = 0.0; long limTick = -100;
	double gLimE = 1.0, gLimLo = -1.0;
	double qsClock = 0.0; int qsPhase = 0;
	double aoaRef = 0.0; bool aoaRefOk = false;
	double snapT = -1.0;
	bool tDive = false, tClimb = false; long tTr = -1000; int tTrSub = -1;
	bool lowSplit = false; double terrSide = 1.0;
	long fgLast = -100000; int fgTicks = 0; double fgRmin = 0.0; int fgFn = 0; long fgStart = -100000; int fgTgt = -1, fgIn4 = 0, fgIn8 = 0, fgN = 0; double fgMiss = 0.0, fgBy = 0.0, fgBz = 0.0;
	int mvel10 = 0; double aimTy = 0.0, aimTz = 0.0; int aimFn = 0; V3 amP = { 0, 0, 0 }; long amN = 0;
	int intent = 0; double intentT = 0.0, intentAge = 0.0, intentSide = 1.0, intentRev = 1.0;
	bool blInit = false, blTyp = false, blHome = false, blBreak = false, blFired = false, blFiredAtk = false; double blDepth = 90.0, blEng = 0.0, blTod = -1e9; int blLast = -1;
	int yHotId = -1; double yHotT = -1e9, yHotUntil = -1e9, yOffT = -1e9; bool yHot = false, yWait = false, yNDone = false; double yWaitT = 0.0; int yWaitDir = 1;
	int bpPh = 0, bpMode = 0, bpSide = 1, bpPasses = 0; bool bpInit = false, bpFired = false; double bpT = 0.0, bpMinR = 1e9;
	int lnBan = -1; double lnBanT = -1e9, lnSixT = -1e9, lnOffT = -1e9;
	std::map<int, double> blSeen; double blLookT = -1e9;	 };
static std::map<int, Pilot> g_p;
static bool ref_mode() { static const int r = getenv("BOB_FAI_REF") && strcmp(getenv("BOB_FAI_REF"), "0") ? 1 : 0; return r != 0; }
static bool env_on(const char* n) { const char* v = getenv(n); return v && strcmp(v, "0"); }
static bool ref_wing() { static const int r = ref_mode() || env_on("BOB_FAI_REFWING"); return r != 0; }
static bool no_stall() { static const int r = ref_mode() || env_on("BOB_FAI_NOSTALLGUARD"); return r != 0; }
static bool no_refstall() { static const int r = getenv("BOB_FAI_REFSTALL") && !strcmp(getenv("BOB_FAI_REFSTALL"), "0"); return r != 0; }
static bool no_reflim() { static const int r = env_on("BOB_FAI_REFSTALL_NOLIM"); return r != 0; }
static double ref_critx() { static const double x = getenv("BOB_FAI_REFCRIT") ? atof(getenv("BOB_FAI_REFCRIT")) : 1.0; return x; }
static bool no_rates() { static const int r = ref_mode() || env_on("BOB_FAI_NORATES"); return r != 0; }
static bool tr() { static const int t = getenv("BOB_TRACE_FAI") ? 1 : 0; return t != 0; }

static void push_cur(Pilot& p) { p.stack.push_back(p.man); }
static void set_man(Pilot& p, int m) { p.man = m; p.first = true; p.mn_time = 0.0; p.sub_count = 0; }
static void pop(Pilot& p) { if (p.stack.empty()) set_man(p, M_NONE); else { const int m = p.stack.back(); p.stack.pop_back(); set_man(p, m); } }
static void push_m(Pilot& p, int m) { p.stack.push_back(m); }

static void init_pilot(Pilot& p, AirStrucPtr me)
{	p.rng.s = 0x9E3779B9u ^ (unsigned(me->uniqueID.count) * 2654435761u) ^ unsigned(getenv("BOB_CENSUS_START") ? atoi(getenv("BOB_CENSUS_START")) : 0);
	if (!p.rng.s) p.rng.s = 1;
	const int cs = int(me->ai.combatskill) / 15 ; p.Skill = cs >= 12 ? 3 : cs >= 8 ? 2 : cs >= 4 ? 1 : 0;
	int c[4] = { 0, 0, 0, 0 }; const int n = p.rng.i(0, 3);
	for (int k = 0; k < n; k++) { int s = p.rng.i(0, 3); while (c[s] >= 2) s = (s + 1) & 3; c[s]++; }
	p.gunnery = p.Skill + c[0]; p.courage = p.Skill + c[2]; p.flying = p.Skill + c[3]; p.subSkill = 4 * p.Skill + n;
	p.convAI = 300.0 + 100.0 * c[0] - 50.0 * c[3] - 40.0 * p.rng.u(0.0, p.Skill + 1.0); if (p.convAI < 200.0) p.convAI = 200.0;
	p.wanderRate = 0.01 + 0.05 / (1.0 + p.rng.u(p.flying, p.flying + 1.0));
	p.sp = p.rng.u(p.Skill - 3.5, 3.5 - p.Skill); p.shootingPoint = p.sp;
	{
		const double mv = double(me->classtype->muzzlevel) * 1e-4; p.bRound = bob_round_of_mvel(long(me->classtype->muzzlevel));
		if (mv > 50.0) { p.bullTime = 1.0 / mv; p.mvel10 = int(mv * 10.0); } }
	p.init = true;
	if (tr()) fprintf(stderr, "[fai] init id=%d nat=%d skill=%d/%d gun=%d fly=%d sub=%d conv=%.0f sp=%.2f bull=%.0f mass=%.0f crit=%.1f vdive=%.0f corner=%.0f minv=%.0f maxg=%.1f vis=%d\n", int(me->uniqueID.count), int(me->nationality),
	                  cs, p.Skill, p.gunnery, p.flying, p.subSkill, p.convAI, p.sp, 1.0 / p.bullTime, double(me->fly.pModel->Mass), aoa_crit_deg(me), me->classtype->maxdivevel * 1e-4, corner_ias(me), me->classtype->minvel * 1e-4, me->fly.pModel->MaxG, int(me->classtype->visible)); }

static bool is_enemy(AirStrucPtr me, AirStrucPtr o)
{	if (o == me || o->nationality == me->nationality || o->Status.deaded || o->Status.deadtime || o->Status.size != AIRSTRUCSIZE) return false;
	if ((o == Persons2::PlayerGhostAC || o == Persons2::PlayerSeenAC) && o != Manual_Pilot.ControlledAC2) return false;
	return me->Distance3D(&o->World) < 3000000; }
static AirStrucPtr by_id(int id)
{	if (id < 0) return 0;
	for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile) if (int(m->uniqueID.count) == id) return AirStrucPtr(m);
	return 0; }

#include "FIGHTAI_BOBSHIM.INC"
static int pick_target(Pilot& p, AirStrucPtr me)
{	std::map<int, std::pair<V3, int> > grp; const V3 mp = pos_of(me);
	for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile)
	{	AirStrucPtr o = AirStrucPtr(m); if (!is_enemy(me, o)) continue;
		if (yalu_sabre(me) && !(p.yHot && me->timeofday * 0.01 < p.yHotUntil) && bl_yalu_km(pos_of(o), 0) < -0.5) continue;
		if (red_blocked(p, me, o)) continue;
		AirStrucPtr l = o->leader ? o->Leader() : o; const int k = l ? int(l->uniqueID.count) : int(o->uniqueID.count);
		std::pair<V3, int>& g = grp[k]; g.first = add(g.first, pos_of(o)); g.second++; }
	int best = -1; double br = 1e18;
	for (std::map<int, std::pair<V3, int> >::iterator i = grp.begin(); i != grp.end(); ++i)
	{	const double r = len(sub(mul(i->second.first, 1.0 / i->second.second), mp)); if (r < br) { br = r; best = i->first; } }
	{
		static const bool s_gto = env_on("BOB_FAI_GROUPTGT_OLD");
		AirStrucPtr u = (me->ai.unfriendly && me->ai.unfriendly->Status.size == AIRSTRUCSIZE) ? AirStrucPtr(me->ai.unfriendly) : 0;
		if (!s_gto && u && is_enemy(me, u) && !(yalu_sabre(me) && !(p.yHot && me->timeofday * 0.01 < p.yHotUntil) && bl_yalu_km(pos_of(u), 0) < -0.5)) { AirStrucPtr l = u->leader ? u->Leader() : u; best = l ? int(l->uniqueID.count) : int(u->uniqueID.count); } }
	{
		static const bool s_bo = env_on("BOB_FAI_BOMBERS_OLD");
		const int vis = me->classtype ? int(me->classtype->visible) : -1;
		if (!s_bo && (vis == int(MIG15) || vis == int(CMIG15)))
		{	double bb = 1e18; int bg = -1;
			for (std::map<int, std::pair<V3, int> >::iterator i = grp.begin(); i != grp.end(); ++i)
			{	AirStrucPtr l = by_id(i->first); if (!l || !l->classtype || l->classtype->aerobaticfactor != AEROBATIC_LOW) continue;
				const double r = len(sub(mul(i->second.first, 1.0 / i->second.second), mp)); if (r < bb) { bb = r; bg = i->first; } }
			if (bg >= 0) best = bg; } }
	{
		static const bool s_bp = (getenv("BOB_FAI_BOMBERPASS") && !strcmp(getenv("BOB_FAI_BOMBERPASS"), "1"));
		if (s_bp && me->classtype && int(me->classtype->visible) == int(HURR))
		{	double bb = 30000.0; int bg = -1;
			for (std::map<int, std::pair<V3, int> >::iterator i = grp.begin(); i != grp.end(); ++i)
			{	AirStrucPtr l = by_id(i->first); if (!l || !l->classtype || l->classtype->aerobaticfactor != AEROBATIC_LOW) continue;
				const double r = len(sub(mul(i->second.first, 1.0 / i->second.second), mp)); if (r < bb) { bb = r; bg = i->first; } }
			if (bg >= 0) best = bg; }
		if (s_bp && me->classtype && int(me->classtype->visible) == int(SPIT))
		{	double bb = 30000.0; int bg = -1;
			for (std::map<int, std::pair<V3, int> >::iterator i = grp.begin(); i != grp.end(); ++i)
			{	AirStrucPtr l = by_id(i->first); if (!l || !l->classtype || l->classtype->aerobaticfactor == AEROBATIC_LOW) continue;
				const double r = len(sub(mul(i->second.first, 1.0 / i->second.second), mp)); if (r < bb) { bb = r; bg = i->first; } }
			if (bg >= 0) best = bg; } }
	if (best >= 0 && best == p.lnBan && me->timeofday * 0.01 < p.lnBanT)
	{	best = -1; br = 1e18;
		for (std::map<int, std::pair<V3, int> >::iterator i = grp.begin(); i != grp.end(); ++i)
		{	if (i->first == p.lnBan) continue; const double r = len(sub(mul(i->second.first, 1.0 / i->second.second), mp)); if (r < br) { br = r; best = i->first; } } }
	if (best < 0) return -1;
	std::vector<int> mem;
	for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile)
	{	AirStrucPtr o = AirStrucPtr(m); if (!is_enemy(me, o)) continue;
		AirStrucPtr l = o->leader ? o->Leader() : o; if ((l ? int(l->uniqueID.count) : int(o->uniqueID.count)) == best) mem.push_back(int(o->uniqueID.count)); }
	return mem.empty() ? -1 : mem[p.rng.i(0, int(mem.size()) - 1)]; }

static double energy(AirStrucPtr a);
static void inc_danger(AirStrucPtr victim, AirStrucPtr att, double cosv, double range)
{	std::map<int, Pilot>::iterator i = g_p.find(int(victim->uniqueID.count)); if (i == g_p.end()) return;
	Pilot& v = i->second; const double dE = (energy(att) - energy(victim)) * 0.1019;
	double k = 1.0 + 0.00125 * dE; if (k < 0.8) k = 0.8; if (k > 1.3) k = 1.3;
	static const bool s_swo = !env_on("BOB_FAI_SABRE_WATCH");
	double reach = 1500.0;
	if (!s_swo && cosv > 0.9 && victim->classtype && int(victim->classtype->visible) == int(F86) && att->classtype
		&& (int(att->classtype->visible) == int(MIG15) || int(att->classtype->visible) == int(CMIG15)) && victim->nationality != att->nationality) reach = 2400.0;
	if (cosv > 0.8 && learn_on(victim) && att->classtype && (int(att->classtype->visible) == int(MIG15) || int(att->classtype->visible) == int(CMIG15)) && victim->nationality != att->nationality) reach = fai_max(reach, 3000.0);
	const double c = fai_max(0.0, cosv - 0.7) * fai_max(0.0, reach - range) * 7e-5 * k;
	static const bool s_vdo = env_on("BOB_FAI_VISDANGER_OLD");
	if (s_vdo) { v.danger += c; if (v.danger > 1.0) v.danger = 1.0;
		if (v.danger_id < 0 || c > v.oldDan) { v.danger_id = int(att->uniqueID.count); v.oldDan = c; } return; }
	const int aid = int(att->uniqueID.count);
	if (v.danger_id < 0 || c > v.oldDan)
	{	if (v.danger_id != aid)
		{	bool covered = false;
			for (std::map<int, Pilot>::iterator w = g_p.begin(); w != g_p.end(); ++w) if (w->second.airClient == int(victim->uniqueID.count)) { AirStrucPtr wa = by_id(w->first);
				if (wa && !wa->Status.deaded && !wa->Status.deadtime) { covered = true; break; } }
			if (!covered && ma_ai_los(victim, att, 0, 0) != 0) return; }
		v.danger_id = aid; }
	v.oldDan = c; v.danger += c; if (v.danger > 1.0) v.danger = 1.0; }
static void set_as_danger(AirStrucPtr victim, AirStrucPtr shooter)
{	static const bool s_off = env_on("BOB_FAI_SETDANGER_OLD"); if (s_off || !victim || !shooter || victim->nationality == shooter->nationality) return;
	std::map<int, Pilot>::iterator i = g_p.find(int(victim->uniqueID.count)); if (i == g_p.end()) return;
	Pilot& v = i->second;
	switch (v.Skill)
	{	case 0: if (v.rng.i(0, 99) < 98) return; if (to_body(body_of(shooter), sub(pos_of(victim), pos_of(shooter))).z > 0.0) return; break;
		case 1: if (ma_ai_los(victim, shooter, 0, 0) != 0) return; if (v.rng.i(0, 99) < 97) return; break;
		default: if (v.mn_time < 1.0) return; }
	v.danger_id = int(shooter->uniqueID.count);
	if (v.tgt < 0) { v.tgt = int(shooter->uniqueID.count); v.stack.clear(); set_man(v, M_NONE); } }

static double speed(AirStrucPtr a) { return len(vel_of(a)); }

static AirStrucPtr pair_wingman(AirStrucPtr me);
static void speed_control(Pilot& p, AirStrucPtr me)
{	double pw = 0.8; p.flaps = 0.0; p.brake = false;
	switch (p.speedMode)
	{	case 1:
		{	AirStrucPtr t = by_id(p.tail);
			if (!t) { pw = 1.0; break; }
			const Body tb = body_of(t), mb = body_of(me);
			V3 Ve = add(sub(pos_of(t), pos_of(me)), add(add(mul(tb.f, p.tailOffV.x), mul(tb.r, -p.tailOffV.y)), mul(tb.u, p.tailOffV.z)));
			const double vz = Ve.z; double k = 0.005 * (200.0 - len(Ve)); const V3 vb = to_body(mb, Ve); const double vx = vb.x;
			k = fai_max(k, unit(vb).x); if (k < 0.0) k = 0.0;
			double cd = dot(unit(vel_of(me)), unit(vel_of(t))); if (cd < 0.0) cd = 0.0; k *= cd;
			if (k > 0.0 && vx < 1000.0)
			{	double x = vx > 300.0 ? 300.0 : vx;
				const double pt = (t->classtype == me->classtype) ? double(t->fly.thrustpercent) / 100.0 : 0.6;
				const double pq = x > 0.0 ? 0.007 * x + 0.005 * vz : 0.03 * x + 0.001 * vz;
				const double dv = speed(me) - speed(t);
				std::map<int, Pilot>::iterator ti = g_p.find(int(t->uniqueID.count)); const double ta = ti != g_p.end() ? ti->second.fwdAcc : 0.0;
				if (dv > 27.0) { p.flaps = 1.0; pw = 0.0; p.brake = true; }
				else { p.flaps = 0.02 * dv + 0.02 * -x; pw = pt + pq - 0.3 * dv - 3.0 * (p.fwdAcc - ta); } }
			else pw = 1.1;
			break; }
		case 6: pw = 1.0; break;
		case 8: pw = 0.0; break;
		case 9: case 11: pw = 1.1; break;
		case 7: pw = p.constPower; break;
		default: pw = 1.0; break; }
	{	static const bool s_oso = env_on("BOB_FAI_OVERSPEED_OLD");
		const double vmax = me->classtype->maxdivevel * 1e-4, iv = ias(me);
		if (!s_oso && iv > 0.8 * vmax) { const double c = (vmax - iv) / vmax; if (pw > c) pw = c; } }
	static const bool s_leadfull = !env_on("BOB_FAI_LEADATTACK");
	if (!ref_wing() && pw > 0.8 && (p.man != M_ATTACK || !s_leadfull) && !p.defending && ias(me) > 1.2 * corner_ias(me) && agl(me) > 1500.0)
	{	AirStrucPtr w = pair_wingman(me);
		if (w)
		{	const V3 rel = sub(pos_of(w), pos_of(me)); const double d = len(rel);
			if (d > 600.0 && to_body(body_of(me), rel).x < 0.0) { const double f = 1.0 - 0.2 * (fai_min(d, 2000.0) - 600.0) / 1400.0; if (pw > f) pw = f; } } }
	if (pw > 1.1) pw = 1.1; if (pw < 0.0) pw = 0.0; p.power = pw; }

static void set_rsd(Pilot& p, double k)
{	if ((p.tick & 15) == 0)
	{	const double m = k * (7.0 - (p.gunnery + p.flying) * 0.5);
		p.wanderNew = mul(unit(v3(p.rng.u(-1, 1), p.rng.u(-1, 1), p.rng.u(-1, 1))), m); }
	p.wander = lerp(p.wander, p.wanderNew, p.wanderRate * 0.75); }

static double aoa_ref(const Pilot& p, AirStrucPtr me)
{	static const bool s_old = !env_on("BOB_FAI_AOANUDGE_REF");
	return (s_old || !p.aoaRefOk) ? aoa_deg(me) : p.aoaRef; }
static void aoa_limit(Pilot& p, AirStrucPtr me, double aoa, double lim, double dist)
{	static const int s_mode = getenv("BOB_FAI_AOALIM") ? atoi(getenv("BOB_FAI_AOALIM")) : 0;
	p.limAoa = lim; p.limTick = p.tick;
	if (!(aoa > lim - 1.5)) return;
	if (s_mode == 0 || (s_mode == 3 && dist <= 600.0)) { increment(me, 0.0, 0.16 * (lim - 1.5 - aoa)); return; }
	if (s_mode == 3) return;
	if (s_mode == 2) { double d = 0.16 * (lim - 1.5 - aoa); if (d < -0.1) d = -0.1; increment(me, 0.0, d); return; }
	if (s_mode == 4 || s_mode == 5) { lim = fai_max(lim, (s_mode == 4 ? 0.6 : 0.45) * aoa_crit_deg(me)); if (!(aoa > lim - 1.5)) return; }
	const double cap = p.elevO - 0.05 * (aoa - (lim - 1.5)); if (p.elev > cap) p.elev = cap; }

static void attack_turn(Pilot& p, AirStrucPtr me, AirStrucPtr t, V3 Ve, double dist, double dt, double slew)
{	(void)t; if (Ve.x < 0.01) Ve.x = 0.01;
	if (p.sub_count == 0) p.oldVe = Ve;
	const V3 W = wref(me); const double kren = bank_deg(me);
	if (Ve.x > 0.95)
	{	p.rud = -6.0 * atan2(Ve.y, Ve.x) + 0.3 * (Ve.y - p.oldVe.y); double e;
		if (!(Ve.z > 0.0) && !(p.rud > 0.9)) { e = 5.0 * atan2(Ve.z, Ve.x) + 6.0 * (Ve.z - p.oldVe.z); p.ail = -1.0 * atan2(Ve.y, Ve.x) - 0.004 * kren + 1.0 * W.x; }
		else { e = 10.0 * atan2(Ve.z, Ve.x) + 6.0 * (Ve.z - p.oldVe.z); p.ail = -6.0 * atan2(Ve.y, Ve.x) - 0.004 * kren + 1.0 * W.x; }
		if (Ve.x > 1.0 - 0.005 * p.Skill) increment(me, 0.1 * R2D * atan2(Ve.y, Ve.x), 0.1 * R2D * atan2(Ve.z, Ve.x));
		if (fabs(p.elev - e) < slew * dt) p.elev = e; else if (p.elev < e) p.elev += slew * dt; else p.elev -= slew * dt; }
	else
	{	p.flaps = (p.Skill >= 2 && Ve.z > 0.5 && dist < 600.0) ? 0.1 : 0.0;
		double k = 0.6 - Ve.z; if (k < 0.0) k = 0.0;
		p.rud = -2.0 * atan2(Ve.y, Ve.x) * k + 0.066 * (Ve.y - p.oldVe.y) * Ve.x + 0.034 * W.z; double e;
		if (!(Ve.z > 0.0) && !(Ve.x < 0.7)) { e = -5.0 * atan2(Ve.z, Ve.x) + 6.0 * (Ve.z - p.oldVe.z) + 0.5 * W.y; p.ail = -1.5 * atan2(Ve.y, Ve.x) - 0.0038 * kren + 0.15 * W.x; }
		else { e = 12.0 * atan2(Ve.z, Ve.x) + 6.0 * (Ve.z - p.oldVe.z) + 0.5 * W.y; if (e < 0.0) e = 0.0; p.ail = -3.5 * atan2(Ve.y, Ve.x) - 0.0038 * kren + 0.15 * W.x; }
		if (e < 0.0) e = 0.0;
		if (fabs(p.elev - e) < slew * dt) p.elev = e; else if (p.elev < e) p.elev += 0.3 * dt; else p.elev -= 0.3 * dt; }
	double lim = 0.054 * (600.0 - dist); if (lim < 4.0) lim = 4.0; const double crit = aoa_crit_deg(me); if (lim > crit) lim = crit;
	const double aoa = aoa_ref(p, me);
	aoa_limit(p, me, aoa, lim, dist);
	if (aoa < -5.0) increment(me, 0.0, 0.12 * (-5.0 - aoa));
	p.oldVe = Ve; p.sub_count++;
	me->fly.pModel->RotVel.z *= 0.95; }

static bool bnz_old() { static const int r = env_on("BOB_FAI_BNZ_OLD"); return r != 0; }
static bool jet_v_prop(AirStrucPtr me, AirStrucPtr t)
{	if (bnz_old() || !t || !me->fly.pModel || !t->fly.pModel || !me->fly.pModel->EngineList || !t->fly.pModel->EngineList || !t->classtype) return false;
	return me->fly.pModel->EngineList->Type == ET_JET && t->fly.pModel->EngineList->Type == ET_PISTON && me->classtype->maxvel * 0.94 > t->classtype->maxvel; }
static bool sabre_v_mig(AirStrucPtr me, AirStrucPtr t)
{	static const bool s_off = !env_on("BOB_FAI_SABRE_ENERGY");
	if (s_off || !t || !me->classtype || !t->classtype || me->nationality == t->nationality) return false;
	const int mv = int(me->classtype->visible), tv = int(t->classtype->visible);
	return mv == int(F86) && (tv == int(MIG15) || tv == int(CMIG15)); }
static bool collision_break(Pilot& p, AirStrucPtr me, AirStrucPtr t, double vbx, double d, double clos)
{	if (!(vbx < -0.94)) return false;
	double lim = 1.5 * (3 - p.Skill); double asp = 1.0;
	if (!bnz_old()) { asp = dot(body_of(t).f, unit(sub(pos_of(me), pos_of(t)))); if (asp < 0.94 && lim > 0.8) lim = 0.8; }
	const bool b = d / clos < lim;
	if (b && tr()) fprintf(stderr, "[fai] id=%d collision break from %d: d=%.0f closure=%.0f his nose %.0f deg off me, skill %d\n", int(me->uniqueID.count), int(t->uniqueID.count), d, clos, acos(fai_max(-1.0, fai_min(1.0, asp))) * R2D, p.Skill);
	return b; }

static double fire_cap(const Pilot& p) { static const int s_old = env_on("BOB_FAI_FIRERANGE_OLD"); return s_old ? 1e9 : 366.0 + 111.0 * (3 - p.Skill); }
static bool boom_old() { static const int s_old = env_on("BOB_FAI_BOOMGATE_OLD"); return s_old != 0; }
static bool boom_trigger(const Pilot& p, AirStrucPtr me, double d)
{	const int vis = int(me->classtype->visible);
	if (!boom_old() && (vis == int(MIG15) || vis == int(CMIG15))) return d < p.convAI + (4 - p.Skill) * 50.0;
	return true; }
static bool lead_old() { static const int r = !env_on("BOB_FAI_LEAD_STREAM"); return r != 0; }
static V3 lead_rv(AirStrucPtr me, AirStrucPtr t, const Body& b)
{	return lead_old() ? sub(vel_of(t), vel_of(me)) : sub(vel_of(t), mul(b.f, speed(me))); }
static double bd_time(const Pilot& p, AirStrucPtr me, double d) { return d * p.bullTime * ma_tof_factor(p.bRound, me->World.Y * 0.01, d, 1.0 / p.bullTime, speed(me)); }
static double bd_drop(double T) { static const int s_off = env_on("BOB_FAI_NODROP") || ma_bdrag_old(); return s_off ? 0.0 : 0.5 * G0 * T * T; }
static bool aimfix_old() { static const int r = env_on("BOB_AIM_FIX_OLD"); return r != 0; }
static V3 wind_at(AirStrucPtr) { return v3(0, 0, 0); }
static bool aim_stream(Pilot&, AirStrucPtr, AirStrucPtr, double, double, V3&, V3&) { return false; }
static void fg_trace(Pilot& p, AirStrucPtr me, AirStrucPtr t, int fn, double d, V3 Tb, double cone, int stage)
{	static const bool s_on = getenv("BOB_TRACE_FGUN") != 0; if (!s_on) return;
	static long s_c[2][2][6]; static unsigned s_k;
	const int sd = me->nationality == NAT_RED ? 1 : 0;
	for (int k = 0; k <= stage && k < 6; k++) s_c[sd][fn][k]++;
	if (p.fire)
	{	const V3 los = unit(sub(pos_of(t), pos_of(me)));
		if (p.tick - p.fgLast > 16)
		{	if (p.fgLast > -100000) fprintf(stderr, "[fge] id=%d nat=%d fn=%d ticks=%d rmin=%.0f\n", int(me->uniqueID.count), int(me->nationality), p.fgFn, p.fgTicks, p.fgRmin);
			const double clos = -dot(sub(vel_of(t), vel_of(me)), los);
			const V3 tf = body_of(t).f; const double asp = acos(fai_max(-1.0, fai_min(1.0, dot(tf, los)))) * R2D;
			const double off = acos(fai_max(-1.0, fai_min(1.0, dot(body_of(me).f, los)))) * R2D;
			fprintf(stderr, "[fgb] id=%d nat=%d fn=%d d=%.0f clos=%.0f asp=%.0f off=%.1f ty=%.1f tz=%.1f cone=%.1f v=%.0f vt=%.0f n=%.1f tn=%.1f aoa=%.1f skill=%d gun=%d tgt=%d\n",
			        int(me->uniqueID.count), int(me->nationality), fn, d, clos, asp, off, Tb.y, Tb.z, cone, speed(me), speed(t), overload(me), overload(t), aoa_deg(me), p.Skill, p.gunnery, int(t->uniqueID.count));
			p.fgTicks = 0; p.fgRmin = d; p.fgFn = fn; p.fgStart = p.tick; p.fgTgt = int(t->uniqueID.count); p.fgIn4 = p.fgIn8 = p.fgN = 0; p.fgMiss = p.fgBy = p.fgBz = 0.0; }
		p.fgLast = p.tick; p.fgTicks++; if (d < p.fgRmin) p.fgRmin = d; }
	if ((++s_k % 3000) == 0)
		for (int a = 0; a < 2; a++) for (int f = 0; f < 2; f++)
			fprintf(stderr, "[fgs] side=%s fn=%d calls=%ld range=%ld ahead=%ld cone=%ld pause=%ld fire=%ld\n", a ? "red" : "un", f, s_c[a][f][0], s_c[a][f][1], s_c[a][f][2], s_c[a][f][3], s_c[a][f][4], s_c[a][f][5]); }

static long g_fg[3][16]; static int g_fgh = 0;
static void fighter_vs_fighter(Pilot& p, AirStrucPtr me, AirStrucPtr t, double dt)
{	if (p.bulletDelay > 0) p.bulletDelay--;
	if (p.bulletDelay == 122) p.bulletDelay = 0;
	const Body b = body_of(me);
	V3 Ve = sub(pos_of(t), pos_of(me)); V3 Vtarg = Ve; const double d = len(Ve);
	static const bool s_nok4 = env_on("BOB_FAI_NOK4");
	const double k9 = 1.0 + 0.15 * p.sp, k4 = s_nok4 ? 0.0 : 5.3e-4 * (1.0 + aoa_deg(me) * 0.007);
	const V3 rv = sub(vel_of(t), vel_of(me)); V3 Vpl = rv; const V3 rvg = lead_rv(me, t, b); V3 q = rvg; q.z += p.sp * 1.5;
	const double bT = bd_time(p, me, d), bZ = bd_drop(bT);
	{	V3 off, vit; if (bT > 1e-4 && aim_stream(p, me, t, d, bT, off, vit))
		{	const V3 rs = sub(vel_of(t), mul(vit, 1.0 / bT)); q = rs; q.z += p.sp * 1.5; Ve = sub(Ve, off); Vtarg = sub(Vtarg, off);
			Ve = add(Ve, mul(q, (bT + d * k4) * k9)); Ve.z += bZ; Vtarg = add(Vtarg, mul(rs, bT)); Vtarg.z += bZ; }
		else {
	Ve = add(Ve, mul(q, (bT + d * k4) * k9)); Ve.z += bZ;
	Vtarg = add(Vtarg, mul(rvg, bT)); Vtarg.z += bZ; } }
	const V3 los = mul(b.f, len(Ve)); V3 corr = sub(Ve, los);
	set_rsd(p, 10.0 - p.Skill * p.Skill * 0.33); corr = add(corr, p.wander); Ve = add(Ve, corr);
	V3 Vb = to_body(b, Vpl); double clos = -Vb.x; if (clos < 0.001) clos = 0.001; Vb = unit(Vb);
	if (collision_break(p, me, t, Vb.x, d, clos)) { push_cur(p); set_man(p, M_TURN); return; }
	const V3 Tb = to_body(b, Vtarg); p.fire = false; p.fireSet = true; p.aimTy = Tb.y; p.aimTz = Tb.z; p.aimFn = 0;
	{	static const bool s_g = getenv("BOB_TRACE_FAIGATE") != 0; static long s_c[3][7];
		if (s_g)
		{	const int sd = me->nationality == NAT_RED ? 1 : 0; const int hum = t == Manual_Pilot.ControlledAC2 ? 2 : sd; long* c = s_c[hum]; g_fgh = hum;
			const double cone = 5.5 + 2.5 * p.gunnery; double n = overload(me); if (n < 0.1) n = 0.1;
			c[0]++; if (d < 600.0) { c[1]++; if (Tb.x > 0.0) { c[2]++; if (fabs(Tb.y) < cone) { c[3]++; if (fabs(Tb.z) < cone) { c[4]++; if (p.bulletDelay < 120) { c[5]++; if (d < p.convAI + (4 - p.Skill) * 200.0 / n) c[6]++; } } } } }
			static unsigned s_k; if ((++s_k % 3000) == 0) for (int k = 0; k < 3; k++) fprintf(stderr, "[faigate] %s ticks=%ld in600=%ld ahead=%ld coneY=%ld coneZ=%ld pauseOK=%ld inConv=%ld\n", k == 0 ? "side-a" : k == 1 ? "side-b(NAT_RED)" : "onSeat", s_c[k][0], s_c[k][1], s_c[k][2], s_c[k][3], s_c[k][4], s_c[k][5], s_c[k][6]); for (int k = 0; k < 3; k++) fprintf(stderr, "[faigate2] %d gate=%ld inCap=%ld nPos=%ld inGate=%ld fireSet=%ld trig=%ld gunReady=%ld cantAim=%ld bdHold=%ld\n", k, g_fg[k][0], g_fg[k][1], g_fg[k][2], g_fg[k][3], g_fg[k][4], g_fg[k][5], g_fg[k][6], g_fg[k][7], g_fg[k][8]); } }
	if (Tb.x > 0.0 && d < 600.0)
	{	bool friend_near = false;
		for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile)
		{	AirStrucPtr o = AirStrucPtr(m); if (o == me || o->nationality != me->nationality || o->Status.deaded || o->Status.deadtime) continue;
			if (len(sub(pos_of(o), pos_of(t))) < d - 10.0 && len(sub(pos_of(o), pos_of(t))) < len(sub(pos_of(o), pos_of(me)))) { friend_near = true; break; } }
		if (friend_near && unit(to_body(b, sub(pos_of(t), pos_of(me)))).x > 0.8) { push_cur(p); set_man(p, M_TURN); return; }
		if (fabs(Tb.y) < 13.0 && fabs(Tb.z) < 13.0) inc_danger(t, me, 0.95, d);
		const double cone = 5.5 + 2.5 * p.gunnery;
		if (fabs(Tb.y) < cone && fabs(Tb.z) < cone && p.bulletDelay >= 120) g_fg[g_fgh][8]++;
		if (fabs(Tb.y) < cone && fabs(Tb.z) < cone && p.bulletDelay < 120)
		{
			static const bool s_onegate = env_on("BOB_FAI_ONEGATE");
			const int vis = int(me->classtype->visible); const bool cannonOnly = !s_onegate && (vis == int(MIG15) || vis == int(CMIG15));
			const double n = overload(me);
			const bool inr = d < fire_cap(p);
			g_fg[g_fgh][0]++; if (inr) { g_fg[g_fgh][1]++; if (n > 0.0) g_fg[g_fgh][2]++; if (d < p.convAI + (4 - p.Skill) * 200.0 / (n < 0.1 ? 0.1 : n)) g_fg[g_fgh][3]++; }
			if (inr && (cannonOnly ? d < p.convAI + (4 - p.Skill) * 75.0 : (s_onegate ? d < p.convAI + (4 - p.Skill) * 200.0 / (n < 0.1 ? 0.1 : n) : n > 0.0 && d < p.convAI + (4 - p.Skill) * 200.0 / n)))
			{	p.fire = true; g_fg[g_fgh][4]++;
				if (p.subSkill > 6) { if (p.sp >= 0.0) p.sp -= dt * 0.15; else p.sp += dt * 0.15; } }
			if (inr) p.bulletDelay += 2;
			if (inr && p.bulletDelay >= 118)
			{	const V3 tw = mul(v3(t->fly.pModel->RotVel.x, t->fly.pModel->RotVel.y, t->fly.pModel->RotVel.z), 100.0);
				int v = int(len(tw) * 130.0); if (v > 45) v = 45;
				p.bulletDelay += p.rng.i(v * (p.Skill + 1), 2 * v * (p.Skill + 1)); }
			set_as_danger(t, me); } }
	{	const double cone = 5.5 + 2.5 * p.gunnery; const int st = !(d < 600.0) ? 0 : !(Tb.x > 0.0) ? 1 : !(fabs(Tb.y) < cone && fabs(Tb.z) < cone) ? 2 : p.fire ? 5 : 3;
		fg_trace(p, me, t, 0, d, Tb, cone, st); }
	Vtarg = Ve; V3 Vn = unit(to_body(b, Ve));
	inc_danger(t, me, Vn.x, d);
	if (Vn.x < 0.3) { Vtarg.z += 0.045 * p.flying * (800.0 + d) * (0.3 - Vn.x); Vn = unit(to_body(b, Vtarg)); }
	attack_turn(p, me, t, Vn, d, dt, 10.0 + p.Skill * 8.0);
	if (agl(me) > 5.0 + (4 - p.Skill) * 5.0 && Vn.x > 0.6 && d < p.convAI * 1.5) { p.speedMode = 1; p.tail = int(t->uniqueID.count); p.tailOffV = v3(-p.convAI * 0.75, 0.0, 0.0); }
	else p.speedMode = 9;
	if (p.sp > 0.0 && p.shootingPoint > p.sp) p.sp += dt * 0.05; else if (p.shootingPoint < p.sp) p.sp -= dt * 0.05; }

static void attack_turn1(Pilot& p, AirStrucPtr me, V3 Ve, double dist, double dt, double slew)
{	if (Ve.x < 0.01) Ve.x = 0.01;
	if (p.sub_count == 0) p.oldVe = Ve;
	const V3 W = wref(me); const double kren = bank_deg(me);
	if (Ve.x > 0.95)
	{	p.rud = -30.0 * atan2(Ve.y, Ve.x) + 1.5 * (Ve.y - p.oldVe.y); double e;
		if (!(Ve.z > 0.0) && !(p.rud > 0.9)) { e = 5.0 * atan2(Ve.z, Ve.x) + 6.0 * (Ve.z - p.oldVe.z); p.ail = -5.0 * atan2(Ve.y, Ve.x) - 0.02 * kren + 5.0 * W.x; }
		else { e = 10.0 * atan2(Ve.z, Ve.x) + 6.0 * (Ve.z - p.oldVe.z); p.ail = -30.0 * atan2(Ve.y, Ve.x) - 0.02 * kren + 5.0 * W.x; }
		if (Ve.x > 1.0 - 0.005 * p.Skill) increment(me, 0.1 * R2D * atan2(Ve.y, Ve.x), 0.1 * R2D * atan2(Ve.z, Ve.x));
		if (fabs(p.elev - e) < slew * dt) p.elev = e; else if (p.elev < e) p.elev += slew * dt; else p.elev -= slew * dt; }
	else
	{	p.flaps = (p.Skill >= 2 && Ve.z > 0.5 && dist < 600.0) ? 0.1 : 0.0;
		double k = 0.6 - Ve.z; if (k < 0.0) k = 0.0;
		p.rud = -30.0 * atan2(Ve.y, Ve.x) * k + 1.0 * (Ve.y - p.oldVe.y) * Ve.x + 0.5 * W.z; double e;
		if (Ve.z > 0.0) { e = 10.0 * atan2(Ve.z, Ve.x) + 6.0 * (Ve.z - p.oldVe.z) + 0.5 * W.y; if (e < 0.0) e = 0.0; }
		else e = -5.0 * atan2(Ve.z, Ve.x) + 6.0 * (Ve.z - p.oldVe.z) + 0.5 * W.y;
		p.ail = -20.0 * atan2(Ve.y, Ve.z) - 0.05 * kren + 5.0 * W.x;
		if (e < 0.0) e = 0.0;
		if (fabs(p.elev - e) < slew * dt) p.elev = e; else if (p.elev < e) p.elev += 0.3 * dt; else p.elev -= 0.3 * dt; }
	double lim = 0.054 * (600.0 - dist); if (lim < 4.0) lim = 4.0; const double crit = aoa_crit_deg(me); if (lim > crit) lim = crit;
	const double aoa = aoa_ref(p, me);
	aoa_limit(p, me, aoa, lim, dist);
	if (aoa < -5.0) increment(me, 0.0, 0.12 * (-5.0 - aoa));
	p.oldVe = Ve; p.sub_count++;
	me->fly.pModel->RotVel.z *= 0.95; }

static void far_turn(Pilot& p, AirStrucPtr me, V3 Ve, double aoa_cmd)
{	const Body b = body_of(me); const V3 W = wref(me); const double kren = bank_deg(me), tang = pitch_deg(me);
	const V3 cw = add(mul(b.r, Ve.z), mul(b.u, Ve.y));
	p.rud = -10.0 * atan2(Ve.y, Ve.x) + 1.0 * W.y;
	double bk = speed(me) / (me->classtype->maxvel * 1e-4) * 45.0; if (bk > 85.0) bk = 85.0;
	double fx = Ve.x; if (fx < 0.0) fx = 0.0;
	double a2;
	if (cw.z >= 0.0) a2 = -0.02 * (bk + kren) * (1.0 - fx) - 0.05 * tang + 1.0 * W.x;
	else a2 = -0.02 * (-bk + kren) * (1.0 - fx) + 0.05 * tang + 1.0 * W.x;
	double a3 = -atan2(Ve.y, Ve.x) - 0.016 * kren + 1.0 * W.x;
	const double aoa = aoa_deg(me);
	const double e5 = -0.1 * (aoa - 10.0) + 0.5 * W.y;
	const double e6 = Ve.z > 0.0 ? -0.1 * (aoa - aoa_cmd) + 0.5 * W.y : 1.0 * Ve.z + 0.5 * W.y;
	if (fabs(Ve.y) < 0.002) { a3 = 0.0; p.rud = 0.0; }
	const V3 w = add(add(mul(b.f, Ve.x), mul(b.r, -Ve.y)), mul(b.u, Ve.z));
	double dy = R2D * (atan2(w.y, w.x) - atan2(b.f.y, b.f.x)); while (dy > 180.0) dy -= 360.0; while (dy < -180.0) dy += 360.0;
	double k = 1.0 - fabs(dy) * 0.01; if (k < 0.0 || Ve.x < 0.0) k = 0.0;
	p.ail = k * a3 + (1.0 - k) * a2;
	p.elev = k * e6 + (1.0 - k) * e5; }

static void boom_attack(Pilot& p, AirStrucPtr me, AirStrucPtr t, double dt)
{	if (p.bulletDelay > 0) p.bulletDelay--;
	if (p.bulletDelay == 122) p.bulletDelay = 0;
	const Body b = body_of(me);
	V3 Ve = sub(pos_of(t), pos_of(me)); V3 Vtarg = Ve; const double d = len(Ve); const double k8 = 1.0 + 0.15 * p.sp;
	const V3 rv = sub(vel_of(t), vel_of(me)); const V3 rvg = lead_rv(me, t, b); V3 q = rvg; q.z += p.sp * 1.5;
	const double bT = bd_time(p, me, d), bZ = bd_drop(bT);
	{	V3 off, vit; if (bT > 1e-4 && aim_stream(p, me, t, d, bT, off, vit))
		{	const V3 rs = sub(vel_of(t), mul(vit, 1.0 / bT)); q = rs; q.z += p.sp * 1.5; Ve = sub(Ve, off); Vtarg = sub(Vtarg, off);
			Ve = add(Ve, mul(q, bT * k8)); Vtarg = add(Vtarg, mul(rs, bT * k8)); Ve.z += bZ; Vtarg.z += bZ; }
		else { Ve = add(Ve, mul(q, bT * k8)); Vtarg = add(Vtarg, mul(rvg, bT * k8)); Ve.z += bZ; Vtarg.z += bZ; } }
	V3 Vb = to_body(b, rv); double clos = -Vb.x; if (clos < 0.001) clos = 0.001; Vb = unit(Vb);
	if (collision_break(p, me, t, Vb.x, d, clos)) { push_cur(p); set_man(p, M_TURN); return; }
	const V3 Tb = to_body(b, Vtarg); p.aimTy = Tb.y; p.aimTz = Tb.z; p.aimFn = 1;
	const V3 los = mul(b.f, len(Ve)); V3 corr = sub(Ve, los);
	set_rsd(p, 11.0 - p.Skill * p.Skill * 0.33); corr = add(corr, p.wander); Ve = add(Ve, corr);
	const double cone = 5.5 + 2.5 * p.gunnery; p.fire = false; p.fireSet = true;
	if (Tb.x > 0.0 && d < 700.0 && fabs(Tb.y) < cone && fabs(Tb.z) < cone && p.bulletDelay < 120)
	{	inc_danger(t, me, 0.8, d);
		if (d < fire_cap(p))
		{	p.fire = boom_trigger(p, me, d);
			if (p.subSkill > 8) { if (p.sp >= 0.0) p.sp -= dt * 0.2; else p.sp += dt * 0.2; }
			p.bulletDelay += 2;
			if (p.bulletDelay >= 118)
			{	const V3 tw = mul(v3(t->fly.pModel->RotVel.x, t->fly.pModel->RotVel.y, t->fly.pModel->RotVel.z), 100.0);
				int v = int(len(tw) * 130.0); if (v > 45) v = 45;
				p.bulletDelay += p.rng.i(v * (p.Skill + 1), 2 * v * (p.Skill + 1)); } }
		if (!boom_old()) set_as_danger(t, me); }
	fg_trace(p, me, t, 1, d, Tb, cone, !(d < 700.0) ? 0 : !(Tb.x > 0.0) ? 1 : !(fabs(Tb.y) < cone && fabs(Tb.z) < cone) ? 2 : p.fire ? 5 : 3);
	Vtarg = Ve; V3 Vn = unit(to_body(b, Ve));
	inc_danger(t, me, Vn.x, d);
	if (Vn.x < 0.9) { Vtarg.z += 0.03 * p.Skill * (800.0 + d) * (0.9 - Vn.x); Vn = unit(to_body(b, Vtarg)); }
	attack_turn(p, me, t, Vn, d, dt, 10.0 + p.Skill * 8.0);
	if (p.sp > 0.0 && p.shootingPoint > p.sp) p.sp += dt * 0.05; else if (p.shootingPoint < p.sp) p.sp -= dt * 0.05; }

static double g_lowTan = 0.0875;
static V3 nose_low(V3 w) { V3 h = v3(w.x, w.y, 0.0); const double l = len(h); if (l < 1e-6) return w; h.z = -g_lowTan * l; return h; }

static int fai_sub_class(const Pilot& p, int sm) { return sm == 1 ? (p.tDive ? 5 : 2) : sm == 2 ? 2 : sm == 3 ? 1 : sm == 4 ? 4 : 3; }
static void fai_tact_sub(Pilot& p, AirStrucPtr me, V3& off)
{
	if (!bdg_tact_path_on(1)) return;
	const int cls = fai_sub_class(p, p.subman); if (!bdg_tact_burnt(me, cls)) return;
	const char* why = ""; const int c = bdg_tact_choose(me, cls, &why); if (c < 0) return;
	const int was = p.subman;
	switch (c) { case 3: p.subman = 0; p.tClimb = true; off = v3(0, 0, 800.0); p.submanDelay = 120; break; case 4: p.subman = 4; p.submanDelay = 240; break;
		case 5: p.subman = 1; p.tDive = true; p.submanDelay = 120; break; case 2: p.subman = 2; p.submanDelay = 60; break; case 1: p.subman = 3; p.submanDelay = 120; break; default: return; }
	if (getenv("BOB_TRACE_TACT") && (p.tick - p.tTr > 100 || p.tTrSub != was * 10 + p.subman) && ((p.tTr = p.tick), (p.tTrSub = was * 10 + p.subman), true)) fprintf(stderr, "[tact] t=%.1f id=%d ADAPT fai sub %d -> %d (class %d -> %d): %s\n", double(mobileitem::timeofday) * 0.01, int(me->uniqueID.count), was, p.subman, cls, c, why); }
static void good_fighter_vs_fighter(Pilot& p, AirStrucPtr me, AirStrucPtr t, double dt)
{	const Body b = body_of(me), tb = body_of(t);
	V3 Ve = sub(pos_of(t), pos_of(me)); const double dh = sqrt(Ve.x * Ve.x + Ve.y * Ve.y);
	V3 Vb = to_body(b, Ve); const double d = len(Vb); const V3 Vt = mul(Vb, 1.0 / (d + 1e-9));
	const double dE = (energy(me) - energy(t)) * 0.1019;
	const V3 rv = sub(vel_of(t), vel_of(me));
	if (p.sub_count == 0) p.submanDelay = 0;
	const int sub0 = p.subman;
	V3 off = v3(0, 0, 0); bool use_off = false;
	if (dh < 1500.0)
	{	double k17 = 3.0 * (Vt.x + 0.2), k13 = 0.0;
		if (Vt.x > -0.2) { V3 vx = unit(add(to_body(b, rv), Vb)); k13 = 10.0 * (vx.x - Vt.x); if (k13 < -1.0) k13 = -1.0; if (k13 > 1.0) k13 = 1.0; }
		if (p.subman == 4 && Vt.x < 0.93 && d < (jet_v_prop(me, t) && Vt.x < 0.9 ? 1000.0 : 300.0)) { p.subman = dE > 500.0 ? 5 : 1; p.submanDelay = 30; }
		if (p.subman != 4 && dE > 300.0 && Vt.x > 0.75) { p.subman = 4; p.submanDelay = 240; }
		const double sc = 0.0015 * dE + 6.0e-4 * dh + k17 + 0.5 * k13;
		if (sc > 0.9 && p.submanDelay == 0)
		{	if (!(Vt.x > 0.5) && !(dh * 2.0 < d)) { p.subman = 3; p.submanDelay = 120; } else { p.subman = 4; p.submanDelay = 240; } }
		else if ((!(dE > 800.0) || p.subman != 0) && !(dE > 1000.0))
		{	if ((!(d > 450.0) || p.subman != 2) && !(d > 600.0)) { if (p.submanDelay == 0) { p.subman = 1; p.submanDelay = 30; } }
			else if (p.submanDelay == 0) { p.subman = 2; p.submanDelay = 60; } }
		else { off = v3(0, 0, 800.0); use_off = true; if (p.submanDelay == 0) { p.subman = 0; p.submanDelay = 30; } } }
	else if (dh < 3000.0)
	{	if (Vt.x < 0.5) { if (p.submanDelay == 0) { p.subman = 3; p.submanDelay = 120; } }
		else if ((!(dE > 600.0) || p.subman != 0) && !(dE > 800.0))
		{	if ((!(dE > -200.0) || p.subman < 4) && !(dE > -100.0)) { off = v3(0, 0, me->World.Y * 0.01); use_off = true; if (p.submanDelay == 0) { p.subman = 0; p.submanDelay = 120; } }
			else if (p.submanDelay == 0) { p.subman = 4; p.submanDelay = 120; } }
		else { off = v3(0, 0, 800.0); use_off = true; if (p.submanDelay == 0) { p.subman = 0; p.submanDelay = 120; } } }
	else { off = v3(0, 0, 1000.0); use_off = true; if (p.submanDelay == 0) { p.subman = 0; p.submanDelay = 180; } }
	if (p.subman != sub0) { p.tDive = p.tClimb = false; fai_tact_sub(p, me, off); }
	if (p.subman == 0 && p.tClimb) off = v3(0, 0, 800.0);
	(void)use_off;
	const V3 hdg = unit(v3(b.f.x, b.f.y, 0.0)), hl = v3(-hdg.y, hdg.x, 0.0);
	int sm = p.subman;
	{	static const bool s_fo = !env_on("BOB_FAI_SABRE_FLOOR");
		if (!s_fo && sabre_v_mig(me, t))
		{	const double ci = corner_ias(me), iv = ias(me);
			if (!p.lowE && iv < 1.1 * ci && d > 1200.0 && agl(me) > 1500.0) { p.lowE = true; if (tr()) fprintf(stderr, "[fai] id=%d sabre speed floor: ias %.0f corner %.0f target %.0f m\n", int(me->uniqueID.count), iv, ci, d); }
			else if (p.lowE && (iv > 1.25 * ci || agl(me) < 1000.0)) p.lowE = false;
			if (p.lowE && sm != 4) sm = 1; }
		else p.lowE = false; }
	{	static const bool s_cn = !(getenv("BOB_FAI_CORNER") && !strcmp(getenv("BOB_FAI_CORNER"), "0"));
		if (s_cn && (sm == 0 || sm == 2 || sm == 3 || sm == 5) && ias(me) < corner_ias(me) && agl(me) > 500.0) p.lowNose = true; else p.lowNose = false;
		double deg = 5.0; if (agl(me) > 1500.0) { const double f = 1.0 - ias(me) / corner_ias(me); deg = 5.0 + 25.0 * (f < 0.0 ? 0.0 : f > 1.0 ? 1.0 : f); }
		g_lowTan = tan(deg / R2D); }
	{	static const bool s_ts = getenv("BOB_TRACE_FAI_SUB") != 0;
		if (s_ts && (p.lastSub % 10) != sm) fprintf(stderr, "[faisub] id=%d nat=%d type=%d %d->%d dE=%.0f alt=%.0f v=%.0f tgt=%d\n", int(me->uniqueID.count), int(me->nationality),
			int(me->classtype ? me->classtype->visible : -1), p.lastSub % 10, sm, dE, me->World.Y * 0.01, speed(me), int(t->uniqueID.count)); }
	p.lastSub = p.lowNose ? 10 + sm : sm;
	switch (sm)
	{	case 0:
		{	V3 w = add(add(mul(tb.f, off.x), mul(tb.r, -off.y)), mul(tb.u, off.z));
			w = sub(add(w, pos_of(t)), pos_of(me));
			V3 h = v3(w.x, w.y, 0.0); const double dd = len(h); h = unit(h);
			V3 tv = vel_of(t); tv.z = 0.0; double cv = speed(me) - dot(h, tv); if (cv < 10.0) cv = 10.0;
			double tt = dd / cv; if (tt < 0.0) tt = 0.0;
			w = add(w, mul(tv, tt)); if (p.lowNose) w = nose_low(w);
			p.speedMode = 9; far_turn(p, me, unit(to_body(b, w)), 4.0); p.sub_count++; break; }
		case 1:
			p.speedMode = 11; p.ail = -0.04 * bank_deg(me); p.elev = -0.04 * (pitch_deg(me) + ((p.tDive && agl(me) > 800.0) ? 30.0 : 5.0)); p.rud = 0.0; break;
		case 2:
		{	p.speedMode = 9; const double side = bank_deg(me) > 0.0 ? -6.0 : 6.0;
			V3 w = add(add(mul(hdg, 100.0), mul(hl, side)), v3(0, 0, 10.0)); if (p.lowNose) w = nose_low(w);
			far_turn(p, me, unit(to_body(b, w)), 4.0); break; }
		case 3:
		{	p.speedMode = 9; V3 w = v3(Ve.x, Ve.y, 0.0); w = unit(w); w.z = p.lowNose ? -g_lowTan : 0.4;
			attack_turn(p, me, t, unit(to_body(b, w)), 1000.0, dt, 15.0); break; }
		case 4:
			boom_attack(p, me, t, dt); p.speedMode = 11; break;
		case 5:
		{	p.speedMode = 11; V3 w = v3(Ve.x, Ve.y, 0.0); w = unit(w); w.z = p.lowNose ? -g_lowTan : 0.95;
			attack_turn1(p, me, unit(to_body(b, w)), 1000.0, dt, 15.0); break; }
		default:
			fighter_vs_fighter(p, me, t, dt); }
	if (p.submanDelay > 0) p.submanDelay--; }

static bool ground_roll_old() { static const bool s_old = env_on("BOB_FAI_GROUND_ROLL_OLD"); return s_old; }
static double ground_roll_aoa(const Pilot& p, AirStrucPtr me)
{	if (ground_roll_old() || !(p.man == M_PULLUP || p.man == M_TERRAIN || p.corrCoeff > 0.3)) return -1.0;
	const double bk = fabs(bank_deg(me)); if (!(bk > 45.0) || !(pitch_deg(me) < 0.0)) return -1.0;
	return bk > 90.0 ? 0.0 : 0.5 * aoa_crit_deg(me); }
static double pullout_need(AirStrucPtr me)
{	static const bool s_old = env_on("BOB_FAI_POULL_OLD"); if (s_old) return 0.0;
	const double v = fai_max(speed(me), 30.0), s = fai_max(0.0, -vel_of(me).z); if (s < 5.0) return 0.0;
	const double bk = fabs(bank_deg(me)), tr = bk > 20.0 ? bk / 90.0 : 0.0, vmin = fai_max(25.0, me->classtype->minvel * 1e-4);
	const double s2 = s + G0 * tr * (bk > 90.0 ? 0.5 : 0.25), roll_drop = tr * 0.5 * (s + s2);
	double n = 0.7 * (v / vmin) * (v / vmin); if (n > 7.0) n = 7.0; if (n < 2.0) n = 2.0;
	const double g = asin(fai_min(1.0, s2 / v)), R = v * v / (G0 * (n - 1.0));
	return 1.5 * (roll_drop + R * (1.0 - cos(g))) + 30.0; }
static void check_ground(Pilot& p, AirStrucPtr me, double dt)
{	if (p.ail > 1.0) p.ail = 1.0; if (p.ail < -1.0) p.ail = -1.0; if (p.elev > 1.0) p.elev = 1.0; if (p.elev < -1.0) p.elev = -1.0;
	{
		static const bool s_tro = env_on("BOB_FAI_TERRAIN_OLD");
		if (!s_tro && p.man != M_TERRAIN && (p.tick % 16) == 0 && agl(me) < 2000.0 && !(p.man == M_PULLUP && vel_of(me).z < 0.0))
		{	const Body b = body_of(me); const V3 v = vel_of(me); const double vh = sqrt(v.x * v.x + v.y * v.y), k5 = 3.0e-4 * me->fly.pModel->Mass * 0.01;
			double side = wref(me).z * 2000.0; if (side < -500.0) side = -500.0; if (side > 500.0) side = 500.0;
			double L = vh * 20.0 * k5 - fabs(side); if (L < 800.0) L = 800.0; if (L > 2500.0) L = 2500.0;
			double dn = -10.0; if (v.z > 0.0) dn -= v.z; if (dn < -30.0) dn = -30.0;
			AirStrucPtr t = by_id(p.tgt);
			if (t) { const V3 tv = unit(to_body(b, sub(pos_of(me), pos_of(t)))); if (tv.x < -0.97) { L = 50.0; dn = 0.0; } }
			V3 hf = v3(b.f.x, b.f.y, 0.0); hf = len(hf) < 1e-6 ? v3(1, 0, 0) : unit(hf); const V3 hl = v3(-hf.y, hf.x, 0.0);
			const double pr = fai_max(0.0, pitch_deg(me)) / R2D;
			const V3 fw = add(mul(hf, cos(pr)), v3(0, 0, sin(pr))), up = add(mul(hf, -sin(pr)), v3(0, 0, cos(pr)));
			const V3 e = add(pos_of(me), add(add(mul(fw, L), mul(hl, side)), mul(up, dn)));
			if (ray_hit(pos_of(me), e) >= 0.0)
			{	if (tr()) fprintf(stderr, "[fai] id=%d terrain ahead (man=%d alt=%.0f ray %.0f m)\n", int(me->uniqueID.count), p.man, agl(me), L);
				push_cur(p); set_man(p, M_TERRAIN); return; } } }
	if (p.man == M_GAIN || p.man == M_PULLUP || p.man == M_TERRAIN) return;
	const double k5 = 3.0e-4 * me->fly.pModel->Mass * 0.01,	 alt = fai_max(agl(me), 0.001), vz = vel_of(me).z;
	const double reach = -vz * 10.0 * k5;
	double over = 1.0 + 7.0 * ((speed(me) - me->classtype->maxdivevel * 1e-4) / (me->classtype->maxdivevel * 1e-4)); if (over > 1.0) over = 1.0; if (over < 0.0) over = 0.0;
	double c2 = 0.0, ce = 0.0, ca = 0.0;
	if (reach > alt || alt < 80.0 || over > 0.0)
	{	c2 = (reach - alt) / alt; if (c2 > 1.0) c2 = 1.0; if (c2 < 0.0) c2 = 0.0; if (c2 < over) c2 = over;
		const V3 W = wref(me);
		ce = -0.12 * (pitch_deg(me) - 5.0) + 3.0 * W.y; ca = -0.07 * bank_deg(me) + 3.0 * W.x;
		if (ca > 2.0) ca = 2.0; if (ca < -2.0) ca = -2.0; if (ce > 2.0) ce = 2.0; if (ce < -2.0) ce = -2.0; }
	const double dk = 0.2;
	if (p.corrCoeff < c2) p.corrCoeff = c2; if (p.corrCoeff > c2) p.corrCoeff *= 1.0 - dk * dt;
	if (ce < 0.0) { if (p.corrElev > ce) p.corrElev = ce; if (p.corrElev < ce) p.corrElev *= 1.0 - dk * dt; }
	else { if (p.corrElev < ce) p.corrElev = ce; if (p.corrElev > ce) p.corrElev *= 1.0 - dk * dt; }
	if (ca < 0.0) { if (p.corrAile > ca) p.corrAile = ca; if (p.corrAile < ca) p.corrAile *= 1.0 - dk * dt; }
	else { if (p.corrAile < ca) p.corrAile = ca; if (p.corrAile > ca) p.corrAile *= 1.0 - dk * dt; }
	const double e_in = p.elev;
	p.ail = p.corrCoeff * p.corrAile + (1.0 - p.corrCoeff) * p.ail;
	p.elev = p.corrCoeff * p.corrElev + (1.0 - p.corrCoeff) * p.elev;
	{	const double lr = ground_roll_aoa(p, me), a = aoa_deg(me);
		if (lr >= 0.0 && p.elev > 0.0 && a > lr) { p.elev -= 0.25 * (a - lr) * p.corrCoeff; if (p.elev < 0.0) p.elev = 0.0; } }
	{	static const int s_tg = getenv("BOB_TRACE_FAI_GROUND") ? atoi(getenv("BOB_TRACE_FAI_GROUND")) : -1;
		if (s_tg == int(me->uniqueID.count) && alt < 2500.0)
			fprintf(stderr, "[gtrace] id=%d man=%d alt=%.0f vz=%.0f v=%.0f reach=%.0f c2=%.2f corr=%.2f ce=%.2f elev_in=%.2f elev=%.2f elevO=%.2f aoa=%.1f pitch=%.0f bank=%.0f n=%.1f mcp=%.2f\n",
			        int(me->uniqueID.count), p.man, alt, vz, speed(me), reach, c2, p.corrCoeff, ce, e_in, p.elev, p.elevO, aoa_deg(me), pitch_deg(me), bank_deg(me), overload(me), 1.0); }
	static const bool s_gold = env_on("BOB_FAI_GROUND_OLD");
	if (!s_gold && alt < 15.0 && me->fly.pModel->Vel.y < 0.0) me->fly.pModel->Vel.y *= 0.85;
	const double tpull = (ref_mode() || !s_gold) ? 2.5 : 2.5 + fai_max(0.0, -vz) / (2.0 * G0);
	const double pneed = pullout_need(me);
	if (-vz * tpull > alt || alt < 20.0 / (p.Skill + 1) || alt < pneed)
	{	if (p.man == M_ATTACK || p.man == M_EDEF || (!s_gold && (p.man == M_REJOIN || p.man == M_FOLLOW || p.man == M_COVER || p.man == M_SPREAD || p.man == M_FOLLOWME))) push_cur(p);
		push_m(p, M_PULLUP); pop(p); p.sub_count = 0;
		if (tr()) fprintf(stderr, "[fai] id=%d pullup alt=%.0f vz=%.0f need=%.0f bank=%.0f aoa=%.1f v=%.0f\n", int(me->uniqueID.count), alt, vz, pneed, bank_deg(me), aoa_deg(me), speed(me)); }
	me->fly.pModel->RotVel.z *= 0.95; }

struct DList { int n; int m[3]; };
static DList dl(int a, int b = -1, int c = -1) { DList d; d.n = b < 0 ? 1 : c < 0 ? 2 : 3; d.m[0] = a; d.m[1] = b; d.m[2] = c; return d; }
struct Cell { DList s[3]; int tb, db; };
static Cell C1(DList a) { Cell c; c.s[0] = c.s[1] = c.s[2] = a; c.tb = c.db = -1; return c; }
static Cell C3(DList a, DList b, DList d) { Cell c; c.s[0] = a; c.s[1] = b; c.s[2] = d; c.tb = c.db = -1; return c; }
static Cell Cm(Cell c, int tb, int db) { c.tb = tb; c.db = db; return c; }
static DList cell_pick(const Cell& c, int skill, bool tB, bool dB)
{	if (tB && c.tb >= 0) return dl(c.tb);
	if (dB && c.db >= 0) return dl(c.db);
	return c.s[skill < 1 ? 0 : skill > 3 ? 2 : skill - 1]; }
static DList table_low(int band, int r, int sk, bool tB, bool dB)
{	Cell c;
	if (band == 3)
	{	if (r == 0) c = C1(dl(67)); else if (r == 1) c = C3(dl(19), dl(19, 29), dl(19, 33, 83)); else if (r == 2) c = C3(dl(19), dl(33, 29), dl(33, 33, 77));
		else if (r == 3) c = C3(dl(19), dl(34, 77), dl(34, 33, 77)); else if (r == 4) c = C3(dl(19), dl(87, 83), dl(87, 83, 77)); else if (r == 5) c = C1(dl(32));
		else if (r <= 7) c = C1(dl(31)); else if (r == 8) c = C3(dl(7), dl(34, 77), dl(34, 77)); else if (r <= 12) c = C3(dl(7), dl(87), dl(87)); else c = C3(dl(34), dl(77), dl(77)); }
	else if (band == 2)
	{	if (r == 0) c = C1(dl(35)); else if (r == 1) c = C3(dl(19), dl(19, 29), dl(19, 83)); else if (r == 2) c = C3(dl(19), dl(33, 29), dl(33, 83)); else if (r == 3) c = C1(dl(34));
		else if (r == 4) c = C3(dl(7), dl(77, 35), dl(77, 83)); else if (r == 5) c = C1(dl(32)); else if (r == 6) c = C3(dl(30), dl(83, 77), dl(83, 77)); else if (r == 7) c = C1(dl(31));
		else if (r == 8) c = C3(dl(83), dl(34, 77), dl(34, 77)); else if (r <= 12) c = C1(dl(77)); else if (r <= 15) c = C3(dl(83), dl(87), dl(87)); else c = C1(dl(29)); }
	else if (band == 1)
	{	if (r == 0) c = Cm(C3(dl(35), dl(101), dl(101)), 101, 87); else if (r == 1) c = C1(dl(77)); else if (r == 2) c = C1(dl(32)); else if (r == 3) c = C3(dl(30), dl(87), dl(87));
		else if (r == 4) c = C1(dl(77)); else if (r == 5) c = C1(dl(87)); else if (r == 6) c = C1(dl(77)); else if (r == 7) c = C3(dl(77), dl(101), dl(101)); else if (r == 8) c = C1(dl(77));
		else if (r == 9) c = C3(dl(77), dl(77, 87), dl(77, 87)); else if (r == 10) c = C3(dl(87), dl(87, 77), dl(87, 77)); else c = C1(dl(29)); }
	else
	{	if (r <= 1) c = Cm(C3(dl(35), dl(101), dl(101)), 101, 87); else if (r == 2) c = C1(dl(32)); else if (r == 3) c = C1(dl(29));
		else if (r <= 6) c = C3(dl(77), dl(77, 77), dl(77, 77, 83)); else if (r == 7) c = C3(dl(30), dl(77), dl(77));
		else c = C3(dl(77), dl(87, 77), dl(87, 87, 77)); }
	return cell_pick(c, sk, tB, dB); }
static DList table_med(int band, int r, bool tB, bool dB)
{	Cell c;
	if (band == 3) { if (r == 0) c = C1(dl(67)); else if (r == 1) { c = C1(dl(19)); if (dB) c = C1(dl(19, 85)); } else if (r == 2) c = C1(dl(33)); else if (r == 3) c = C1(dl(34));
		else if (r == 4) c = Cm(C1(dl(31)), -1, 85); else if (r == 5) c = C1(dl(13)); else if (r <= 7) c = C1(dl(85)); else if (r == 8) c = C1(dl(77)); else c = Cm(C1(dl(77)), 77, 30); }
	else if (band == 2) { if (r == 0) c = C1(dl(27)); else if (r <= 2) c = C1(dl(77)); else if (r == 3) c = C1(dl(34)); else if (r == 4) c = C1(dl(31)); else if (r == 5) c = C1(dl(33));
		else if (r == 6) c = C1(dl(34)); else if (r == 7) c = Cm(C1(dl(31)), -1, 85); else if (r == 8) c = C1(dl(13)); else if (r == 9) c = C1(dl(85)); else c = Cm(C1(dl(77)), 77, 30); }
	else if (band == 1) { if (r == 0) c = C1(dl(27)); else if (r <= 2) c = C1(dl(77)); else if (r == 3) c = C1(dl(15)); else if (r == 4) c = C1(dl(77)); else if (r == 5) c = C1(dl(101));
		else if (r == 6) c = C1(dl(87)); else if (r <= 8) c = C1(dl(101)); else c = C1(dl(77)); }
	else { if (r == 0) c = C1(dl(27)); else if (r <= 2) c = C1(dl(77)); else if (r == 3) c = C1(dl(101)); else if (r == 4) c = C1(dl(77)); else if (r <= 6) c = C1(dl(87)); else c = C1(dl(77)); }
	return cell_pick(c, 1, tB, dB); }
static DList table_neut(int band, int r, int sk, bool tB, bool dB)
{	Cell c;
	if (band == 3)
	{	if (r == 0) c = C1(dl(19)); else if (r == 1) c = C3(dl(19), dl(19, 29), dl(19, 33, 83)); else if (r == 2) c = C3(dl(19), dl(33, 29), dl(33, 33, 77));
		else if (r == 3) c = C3(dl(19), dl(34, 7), dl(34, 33, 77)); else if (r == 4) c = C3(dl(19), dl(77, 83), dl(77, 83, 77)); else if (r == 5) c = C1(dl(32));
		else if (r <= 7) c = C1(dl(31)); else if (r == 8) c = C3(dl(7), dl(34, 77), dl(34, 77)); else if (r <= 12) c = C3(dl(7), dl(87), dl(87)); else c = C3(dl(34), dl(77), dl(77)); }
	else if (band == 2)
	{	if (r == 0) c = C1(dl(77)); else if (r == 1) c = C3(dl(19), dl(19, 29), dl(19, 83)); else if (r == 2) c = C3(dl(19), dl(33, 29), dl(33, 83)); else if (r == 3) c = C1(dl(34));
		else if (r == 4) c = C3(dl(7), dl(77, 35), dl(77, 83)); else if (r == 5) c = C1(dl(32)); else if (r == 6) c = C3(dl(30), dl(83, 77), dl(83, 77)); else if (r == 7) c = C1(dl(31));
		else if (r == 8) c = C3(dl(7), dl(34, 77), dl(34, 77)); else if (r <= 12) c = C1(dl(77)); else if (r <= 15) c = C3(dl(29), dl(87), dl(87)); else c = C1(dl(29)); }
	else if (band == 1)
	{	if (r == 0) c = Cm(C1(dl(35)), 77, 87); else if (r == 1) c = C1(dl(77)); else if (r == 2) c = C1(dl(32)); else if (r == 3) c = C3(dl(30), dl(101), dl(101)); else if (r == 4) c = C1(dl(77));
		else if (r == 5) c = C1(dl(87)); else if (r == 6) c = C3(dl(36), dl(77), dl(77)); else if (r == 7) c = C3(dl(37), dl(77), dl(77)); else if (r == 8) c = C3(dl(56), dl(77), dl(77));
		else if (r == 9) c = C3(dl(77), dl(77, 87), dl(77, 87)); else if (r == 10) c = C3(dl(87), dl(87, 77), dl(87, 77)); else c = C1(dl(29)); }
	else
	{	if (r == 0) c = Cm(C1(dl(77)), 101, 87); else if (r == 1) c = C1(dl(77)); else if (r == 2) c = C1(dl(32)); else if (r == 3) c = C1(dl(29));
		else if (r <= 6) c = C3(dl(77), dl(77, 77), dl(77, 101, 83)); else if (r == 7) c = C3(dl(30), dl(101), dl(101)); else c = C3(dl(77), dl(87, 77), dl(87, 87, 77)); }
	return cell_pick(c, sk, tB, dB); }

static DList defence_tree(Pilot& p, AirStrucPtr me, AirStrucPtr d)
{	const Body b = body_of(me); const V3 rel = sub(pos_of(d), pos_of(me)); const double dist = len(rel);
	const V3 hf = unit(v3(b.f.x, b.f.y, 0.0)); const double vecX = dot(hf, unit(v3(rel.x, rel.y, rel.z)));
	const double onMeX = dot(body_of(d).f, unit(mul(rel, -1.0)));
	const double dE = (energy(me) - energy(d)) * 0.1019, dV = len(sub(vel_of(d), vel_of(me))), alt = agl(me);
	const bool tB = false;
	const bool dB = alt > 2000.0 && me->classtype->maxvel * 1e-4 > d->classtype->maxvel * 1e-4 + 10.0;
	double M = 1.0 - fabs(dist - 500.0) / 300.0; if (M < 0.0) M = 0.0; const double M2 = M * M;
	const int band = alt > 3500.0 ? 3 : alt > 1100.0 ? 2 : alt > 350.0 ? 1 : 0;
	{	static const bool s_sbo = env_on("BOB_FAI_SABRE_BREAK_OLD");
		if (!s_sbo && p.Skill >= 1 && me->classtype && int(me->classtype->visible) == int(F86) && dist < 1000.0 && onMeX > 0.9
			&& to_body(b, rel).x < -0.5 && d->classtype && d->classtype->aerobaticfactor != AEROBATIC_LOW)
		{	if (tr()) fprintf(stderr, "[fai] id=%d sabre break into %d at %.0f m\n", int(me->uniqueID.count), int(d->uniqueID.count), dist);
			return dl(77); } }
	if (p.Skill == 0)
	{	if (vecX > 0.9) return dl(27);
		if (p.flying == 0 && p.rng.i(0, 999) < 30) return dl(p.courage == 2 ? 95 : 96);
		const int r = p.rng.i(0, 15);
		if (r <= 2 || (r >= 10 && r <= 12)) return dl(14); if (r <= 4) return dl(22); if (r == 5) return dl(16); if (r == 6) return dl(39); if (r == 7) return dl(38);
		if (r <= 9) return dl(15); return dl(28); }
	if (dE > 500.0)
	{	if (vecX > 0.9) return dl(27);
		const int r = p.rng.i(0, 6);
		if (onMeX <= 0.9 || M2 >= 0.04) return r == 0 ? dl(16) : r <= 3 ? dl(27) : r == 4 ? dl(42) : dl(16);
		return r == 0 ? dl(15) : r <= 3 ? dl(27) : r == 4 ? dl(28) : dl(15); }
	if (dE > 200.0)
	{	if (vecX > 0.9) return dl(27);
		const int r = p.rng.i(0, 5);
		if (r == 1) return dl(58); if (r == 2) return dl(30); if (r == 3) return dl(35); if (r >= 4) return dl(41);
		return (onMeX > 0.9 && M2 > 0.04) ? dl(41) : dl(67); }
	if (dE > -250.0)
	{	if (vecX > 0.9) return dl(27);
		if (dV >= 50.0 && onMeX > 0.8) { const int r = p.rng.i(0, 3); if (r == 1) return dl(34); if (r == 2) return dl(34, 77); if (r == 3) return dB ? dl(58, 85) : dl(58); return dl(101); }
		if (onMeX <= 0.8) return dB ? dl(67, 85) : dl(67);
		return M2 >= 0.04 ? table_med(band, p.rng.i(0, band == 2 ? 12 : 10), tB, dB) : table_neut(band, p.rng.i(0, band >= 2 ? 17 : 11), p.Skill, tB, dB); }
	return table_low(band, p.rng.i(0, band >= 2 ? 17 : 11), p.Skill, tB, dB); }

static AirStrucPtr pair_leader(AirStrucPtr me)
{	AirStrucPtr fl = me->leader ? me->Leader() : me; if (!fl || fl == me) return 0;
	const int pos = int(me->uniqueID.count) - int(fl->uniqueID.count); if (pos <= 0 || (pos & 1) == 0) return 0;
	AirStrucPtr L = by_id(int(me->uniqueID.count) - 1);
	return (L && L->nationality == me->nationality && !L->Status.deaded && !L->Status.deadtime) ? L : 0; }
static AirStrucPtr pair_wingman(AirStrucPtr me)
{	AirStrucPtr w = by_id(int(me->uniqueID.count) + 1); return (w && w->nationality == me->nationality && pair_leader(w) == me) ? w : 0; }
static bool is_human(AirStrucPtr a) { return a == Manual_Pilot.ControlledAC2 && !getenv("BOB_AI_PILOT"); }
static Pilot& leader_state(AirStrucPtr L)
{	Pilot& q = g_p[int(L->uniqueID.count)];
	if (!q.init) init_pilot(q, L);
	if (is_human(L)) { const int now = mobileitem::timeofday; if (q.lastT >= 0 && now > q.lastT) { q.danger -= 0.01 * (now - q.lastT) / 3.0; if (q.danger < 0.0) q.danger = 0.0; q.oldDan -= 0.005 * (now - q.lastT) / 3.0; if (q.oldDan < 0.0) q.oldDan = 0.0; } q.lastT = now; }
	return q; }
static void wingman_attacks(Pilot& p)
{	Rng& R = p.rng; const double b = R.i(0, 1);
	if (!ref_wing())
	{	const double side = b ? 1.0 : -1.0;
		p.spread = v3(-150.0, 150.0 * side, 0.0); p.followOff = v3(150.0, -150.0 * side, 0.0); set_man(p, M_SPREAD); return; }
	p.followOff = v3(100.0, 0.0, 20.0);
	if (p.Skill == 0)
	{	if (p.flying <= 0) p.followOff = v3(R.u(150, 200), 100 - b * 200 + R.u(-50, 50), R.u(-10, 50));
		else if (p.flying == 1) p.followOff = v3(R.u(100, 150), 200 - b * 400 + R.u(-50, 50), R.u(-10, 20));
		else p.followOff = v3(R.u(50, 100), 300 - b * 600 + R.u(-50, 50), R.u(-20, 10));
		set_man(p, M_FOLLOW); }
	else if (p.Skill == 1)
	{	if (p.flying <= 1) p.spread = v3(R.u(50, 100), 300 - b * 600 + R.u(-50, 50), R.u(-20, 10));
		else if (p.flying == 2) p.spread = v3(R.u(-50, 50), 300 - b * 600 + R.u(-50, 50), R.u(-10, 10));
		else p.spread = v3(R.u(-20, 20), 350 - b * 700 + R.u(-50, 50), R.u(-10, 10));
		set_man(p, M_COVER); }
	else
	{	const int f = p.flying - p.Skill;
		if (f <= 0) p.spread = v3(R.u(-20, 20), 350 - b * 700 + R.u(-50, 100), 0.0);
		else if (f == 1) p.spread = v3(R.u(-100, -300), 350 - b * 700 + R.u(-50, 100), 0.0);
		else p.spread = v3(R.u(-10, -100), 350 - b * 700 + R.u(-50, 100), -20.0);
		set_man(p, M_SPREAD); } }
static bool request_cover(AirStrucPtr helper, AirStrucPtr leader, int danger_id)
{	std::map<int, Pilot>::iterator hi = g_p.find(int(helper->uniqueID.count)); if (hi == g_p.end() || !hi->second.init) return false;
	if (!ref_wing() && pair_leader(helper) == leader) return true;
	Pilot& h = hi->second; AirStrucPtr hd = by_id(h.danger_id);
	if (hd) { std::map<int, Pilot>::iterator di = g_p.find(int(hd->uniqueID.count));
		if (di != g_p.end() && di->second.tgt == int(helper->uniqueID.count) && len(sub(pos_of(hd), pos_of(helper))) <= 600.0 + 200.0 * h.Skill) return false; }
	AirStrucPtr d = by_id(danger_id);
	if (d && !d->Status.deaded && len(sub(pos_of(d), pos_of(leader))) <= 3000.0)
	{	h.stack.clear(); h.defending = false; set_man(h, M_ATTACK); h.tgt = danger_id;
		if (tr()) fprintf(stderr, "[fai] id=%d covers %d against %d\n", int(helper->uniqueID.count), int(leader->uniqueID.count), danger_id); }
	return true; }

}
AirStrucPtr ma_fai_follow_me(AirStrucPtr leader, int intent);
namespace fai {

static bool bpass_on();
static bool is_bomber(AirStrucPtr t);
static bool bgun_on(AirStrucPtr me, AirStrucPtr t) { static const int r = (getenv("BOB_FAI_BGUN") && !strcmp(getenv("BOB_FAI_BGUN"), "1")) ? 1 : 0; return r && is_bomber(t) && !is_bomber(me); }
static bool bp_real_threat(AirStrucPtr me, AirStrucPtr o)
{	const V3 ro = sub(pos_of(me), pos_of(o)); const double r = len(ro); if (r > 600.0 || r < 1.0) return false;
	if (to_body(body_of(me), mul(ro, -1.0)).x > 0.0) return false;
	return dot(body_of(o).f, unit(ro)) >= 0.9; }
static bool ed_take(Pilot& p, AirStrucPtr me, AirStrucPtr d, const char* why);
static bool jk_on(); static bool ed_on(AirStrucPtr me); static bool ed_fighter(AirStrucPtr me, AirStrucPtr o); static bool ed_sees_threat(AirStrucPtr me, AirStrucPtr d);
static void set_priorities(Pilot& p, AirStrucPtr me)
{	if (p.man == M_EDEF) return;
	AirStrucPtr d = by_id(p.danger_id);
	if (d && (d->Status.deaded || d->Status.deadtime || d->nationality == me->nationality)) { d = 0; p.danger_id = -1; }
	const double thr = (1.0 - 0.12 * p.Skill) * p.rng.u(0.95, 1.01);
	if (d && p.man == M_BPASS && bpass_on() && !is_bomber(me) && !bp_real_threat(me, d)) d = 0;
	if (d && p.danger > thr && !(d->classtype && d->classtype->aerobaticfactor == AEROBATIC_LOW))
	{	AirStrucPtr t = by_id(p.tgt);
		if (t && t == d && (p.man == M_ATTACK || p.man == M_EATTACK)) { std::map<int, Pilot>::iterator ti = g_p.find(int(t->uniqueID.count));
			if (ti != g_p.end() && ti->second.danger > 0.5 && ti->second.danger_id == int(me->uniqueID.count)) return; }
		if (bl_on(p))
		{	bl_look(p, me);
			if (!bl_seen(p, int(d->uniqueID.count), me->timeofday * 0.01)) { bl_event(p, me, BL_UNSEEN); return; }
			const double dd = len(sub(pos_of(d), pos_of(me)));
			const bool inTree = p.defending && p.man != M_BRUN && p.man != M_NONE;
			if (!inTree && dd > 1200.0) { if (p.man != M_BRUN) bl_run(p, me, BL_BOUNCE_RUN); p.defending = true; return; }
			if (!inTree && p.man == M_BRUN) { p.defending = false; bl_event(p, me, BL_BOUNCE_DEF); } }
		static const bool s_rdo = env_on("BOB_FAI_REDECIDE_OLD");
		const bool offDef = !s_rdo && p.defending && p.stack.empty() && (p.man == M_EATTACK || p.man == M_FOLLOW || p.man == M_COVER || p.man == M_SPREAD || p.man == M_REJOIN);
		if (!p.defending || p.man == M_NONE || offDef || (p.man == M_ATTACK && p.tgt != p.danger_id && p.stack.empty()))
		{	const V3 rel = sub(pos_of(d), pos_of(me)); const double dist = len(rel);
			if (to_body(body_of(me), rel).x < 0.0 && dist < 2000.0 && dist < 300.0)
			{	AirStrucPtr w = pair_wingman(me); std::map<int, Pilot>::iterator wi = w ? g_p.find(int(w->uniqueID.count)) : g_p.end();
				if (!w || wi == g_p.end() || wi->second.tgt != p.danger_id)
				{	bool ok = false;
					if (w) ok = request_cover(w, me, p.danger_id);
					if (!ok && p.Skill >= 2)
					{	AirStrucPtr nf = 0; double nr = 8000.0;
						for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile)
						{	AirStrucPtr o = AirStrucPtr(m); if (o == me || o == w || o->nationality != me->nationality || o->Status.deaded || o->Status.deadtime || !o->classtype || o->classtype->aerobaticfactor == AEROBATIC_LOW) continue;
							const double r = len(sub(pos_of(o), pos_of(me))); if (r < nr) { nr = r; nf = o; } }
						if (nf) request_cover(nf, me, p.danger_id); } } }
			if (jk_on() && ed_on(me) && ed_fighter(me, d) && !ed_sees_threat(me, d)) return;
			if (ed_take(p, me, d, "threat level")) return;
			DList L = defence_tree(p, me, d); p.defending = true; p.stack.clear();
			if (L.m[0] == M_ATTACK || L.m[0] == 101) p.tgt = int(d->uniqueID.count);
			set_man(p, L.m[0]); for (int k = 1; k < L.n; k++) push_m(p, L.m[k]); announce(me, 7);
			if (tr()) fprintf(stderr, "[fai] id=%d defend from %d (threat %.2f > %.2f): %d %d %d\n", int(me->uniqueID.count), p.danger_id, p.danger, thr, L.m[0], L.n > 1 ? L.m[1] : -1, L.n > 2 ? L.m[2] : -1); } }
	else if (p.defending) { p.defending = false; p.stack.clear(); set_man(p, M_NONE); } }

#include "FIGHTAI_DEF.INC"

static bool bpass_on() { static const int r = (getenv("BOB_FAI_BOMBERPASS") && !strcmp(getenv("BOB_FAI_BOMBERPASS"), "1")) ? 1 : 0; return r != 0; }
static bool bpass_tr() { static const int r = getenv("BOB_TRACE_BPASS") ? 1 : 0; return r != 0; }
static bool is_bomber(AirStrucPtr t) { return t && t->classtype && t->classtype->aerobaticfactor == AEROBATIC_LOW; }
static void bomber_pass(Pilot& p, AirStrucPtr me, AirStrucPtr t, double dt)
{	const double now = me->timeofday * 0.01; const int id = int(me->uniqueID.count);
	const V3 mp = pos_of(me), tp = pos_of(t), rel = sub(tp, mp); const double d = len(rel);
	const Body mb = body_of(me), tb = body_of(t); const V3 tv = vel_of(t);
	V3 hv = v3(tv.x, tv.y, 0.0); hv = len(hv) < 5.0 ? v3(tb.f.x, tb.f.y, 0.0) : hv; hv = unit(hv);
	const V3 lv = v3(-hv.y, hv.x, 0.0);
	const V3 rb = unit(mul(rel, -1.0));
	const double cosTail = dot(rb, mul(hv, -1.0)), cosHead = dot(rb, hv);
	const double openR = 230.0 + 80.0 * (3 - p.Skill), breakR = 91.0 + 20.0 * (3 - p.Skill);
	const double vmy = fai_max(speed(me), 100.0);
	{	if (!p.bpInit)
		{	p.bpInit = true; p.bpPh = 0; p.bpT = 0.0; p.bpFired = false; p.bpPasses = 0; p.bpMinR = 1e9;
			p.bpMode = (p.Skill >= 2 && cosHead > 0.3) ? 1 : 0;
			const double sd = dot(rb, lv); p.bpSide = sd > 0.0 ? 1 : sd < 0.0 ? -1 : (p.rng.i(0, 1) ? 1 : -1);
			if (bpass_tr()) fprintf(stderr, "[bpass] t=%.1f id=%d nat=%d start tgt=%d mode=%s side=%d skill=%d range=%.0f alt=%.0f v=%.0f tv=%.0f openR=%.0f breakR=%.0f\n", now, id, int(me->nationality), int(t->uniqueID.count),
				p.bpMode ? "head-on" : "quarter", p.bpSide, p.Skill, d, mp.z, speed(me), speed(t), openR, breakR); } }
	p.bpT += dt;
	if ((p.tick & 7) == 0)
	{
		for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile)
		{	AirStrucPtr o = AirStrucPtr(m); if (!is_enemy(me, o) || !o->classtype || o->classtype->aerobaticfactor == AEROBATIC_LOW || o->Status.deaded || o->Status.deadtime) continue;
			const V3 ro = sub(mp, pos_of(o)); const double r = len(ro); if (r > 600.0) continue;
			if (to_body(mb, mul(ro, -1.0)).x > 0.0) continue;
			if (dot(body_of(o).f, unit(ro)) < 0.9) continue;
			if (p.danger < 1.2) { const bool fresh = p.danger_id != int(o->uniqueID.count); p.danger = 1.2; p.danger_id = int(o->uniqueID.count);
				if (fresh && bpass_tr()) fprintf(stderr, "[bpass] t=%.1f id=%d defend first: fighter %d at %.0f m on my tail (phase %d)\n", now, id, int(o->uniqueID.count), r, p.bpPh); }
			break; } }
	if (d < p.bpMinR) p.bpMinR = d;
	switch (p.bpPh)
	{	case 0:
		{	V3 E; const double ent = p.bpMode == 1 ? 1400.0 : 1500.0; bool geom;
			if (p.bpMode == 1)
			{	E = add(add(tp, mul(hv, 1100.0)), mul(lv, 90.0 * p.bpSide));
				const double tgo = len(sub(E, mp)) / vmy; E = add(E, mul(tv, tgo));
				geom = dot(mb.f, unit(rel)) > 0.8; }
			else
			{	const double sc = d > 2000.0 ? 1.0 : d / 2000.0;
				const V3 off = add(mul(lv, p.bpSide * 500.0 * sc), v3(0.0, 0.0, 250.0 * sc));
				const double vc = fai_max(speed(me), 0.75 * me->classtype->maxvel * 1e-4);
				const V3 r0 = add(sub(tp, mp), off); const double aa = dot(tv, tv) - vc * vc, bb = 2.0 * dot(r0, tv), cc = dot(r0, r0);
				double T = len(r0) / vc; const double disc = bb * bb - 4.0 * aa * cc;
				if (aa < -1.0 && disc >= 0.0) { const double T2 = (-bb - sqrt(disc)) / (2.0 * aa); if (T2 > 0.0) T = T2; }
				if (T > 150.0) T = 150.0;
				E = add(add(tp, off), mul(tv, T));
				geom = dot(mb.f, unit(rel)) > 0.7; }
			if (d < ent && geom) { p.bpPh = 1; p.bpT = 0.0; p.bpFired = false;
				if (bpass_tr()) fprintf(stderr, "[bpass] t=%.1f id=%d attack range=%.0f cosTail=%.2f v=%.0f/%.0f alt=%.0f pass=%d\n", now, id, d, cosTail, speed(me), speed(t), mp.z, p.bpPasses); break; }
			if (p.bpT > 40.0 && d < 2500.0) { p.bpPh = 1; p.bpT = 0.0; p.bpFired = false; break; }
			V3 Ea = sub(E, mp);
			if (d > 3000.0) { const double hz = sqrt(Ea.x * Ea.x + Ea.y * Ea.y), cap = 0.03 * hz; if (Ea.z > cap) Ea.z = cap; else if (Ea.z < -cap) Ea.z = -cap; }
			const V3 aim = unit(to_body(mb, Ea));
			far_turn(p, me, aim, 10.0); p.speedMode = 9; p.fire = false; p.fireSet = false;
			if (bpass_tr() && p.bpPasses == 0 && (p.tick % 800) == 0) fprintf(stderr, "[bpass] t=%.1f id=%d approach range=%.0f v=%.0f/%.0f\n", now, id, d, speed(me), speed(t));
			break; }
		case 1:
		{	fighter_vs_fighter(p, me, t, dt);
			if (p.man != M_BPASS)
			{	if (bpass_tr()) fprintf(stderr, "[bpass] t=%.1f id=%d break range=%.0f minR=%.0f fired=%d reason=collision\n", now, id, d, p.bpMinR, int(p.bpFired));
				p.bpPh = 2; p.bpT = 0.0; break; }
			p.speedMode = 9;
			if (p.fire && d > openR) p.fire = false;
			if (p.fire && !p.bpFired) { p.bpFired = true; if (bpass_tr()) fprintf(stderr, "[bpass] t=%.1f id=%d open-fire range=%.0f (openR %.0f) cosTail=%.2f closure=%.0f\n", now, id, d, openR, cosTail, speed(me) - speed(t)); }
			const double bx = to_body(mb, rel).x;
			if (d < breakR || (bx < 0.0 && d < 500.0) || p.bpT > 28.0)
			{	if (bpass_tr()) fprintf(stderr, "[bpass] t=%.1f id=%d break range=%.0f minR=%.0f fired=%d reason=%s alt=%.0f v=%.0f\n", now, id, d, p.bpMinR, int(p.bpFired), d < breakR ? "range" : bx < 0.0 ? "passed" : "timeout", mp.z, speed(me));
				p.bpPh = 2; p.bpT = 0.0; p.fire = false; p.fireSet = false; }
			break; }
		case 2:
		{	const double bl = dot(rel, v3(-mb.f.y, mb.f.x, 0.0));
			const double away = bl > 0.0 ? -1.0 : 1.0;
			const V3 aim = d_level_aim(me, 800.0, away * 500.0, agl(me) > 700.0 ? -220.0 : 0.0);
			far_turn(p, me, aim, 10.0); p.speedMode = 9; p.fire = false; p.fireSet = false;
			if (p.bpT > 2.5 && d > 200.0) { p.bpPh = 3; p.bpT = 0.0; } else if (p.bpT > 6.0) { p.bpPh = 3; p.bpT = 0.0; }
			break; }
		default:
		{	const V3 aim = d_level_aim(me, 1000.0, 0.0, 130.0);
			far_turn(p, me, aim, 8.0); p.speedMode = 9; p.fire = false; p.fireSet = false;
			const double extR = 1000.0 + 150.0 * (3 - p.Skill);
			if ((d > extR && p.bpT > 3.0) || p.bpT > 16.0 || agl(me) > 4000.0)
			{	p.bpPasses++; p.bpPh = 0; p.bpT = 0.0; p.bpFired = false; p.bpMinR = 1e9;
				const double sd = dot(rb, lv); p.bpSide = sd > 0.0 ? 1 : sd < 0.0 ? -1 : p.bpSide;
				p.bpMode = (p.Skill >= 2 && cosHead > 0.3) ? 1 : 0;
				if (bpass_tr()) fprintf(stderr, "[bpass] t=%.1f id=%d reposition range=%.0f pass=%d mode=%s side=%d alt=%.0f v=%.0f\n", now, id, d, p.bpPasses, p.bpMode ? "head-on" : "quarter", p.bpSide, mp.z, speed(me)); }
			break; } } }


#include "FIGHTAI_PILOTMA.INC"
enum { ED_EXT = 0, ED_BUNT = 1, ED_DIVE = 2, ED_BREAK = 3, ED_JINK = 4 };
struct EdState
{	int id = -1, ph = ED_EXT, side = 1, ws = 1, nj = 0; bool gOn = false, run = false, rock = false;
	double t0 = 0.0, seenT = -1e9, seenR = 0.0, seenAot = 180.0, seenBata = 0.0, seenLat = 0.0, pR = 0.0, pRt = -1.0, pvc = 0.0, pvct = -1.0;
	double buntLast = -1e9, wt = 0.0, ei = 0.0, chkT = -1e9, trT = -1e9, enterT = -1e9, bgam = -35.0;
	double thrT = -1e9, calmT = -1.0, hitReactT = -1e9, chkHdg = 0.0; bool chkDone = true; };
static std::map<int, EdState> g_ed;
static bool ed_tr() { static const int t = getenv("BOB_TRACE_EDEF") ? 1 : 0; return t != 0; }
static double ed_env(const char* n, double d) { const char* e = getenv(n); return e ? atof(e) : d; }
static bool ed_switch() { static const int on = (getenv("BOB_FAI_EDEF") && !strcmp(getenv("BOB_FAI_EDEF"), "0")) ? 0 : 1; return on != 0; }
static bool jk_on() { static const int on = (getenv("BOB_FAI_JINK") && !strcmp(getenv("BOB_FAI_JINK"), "0")) ? 0 : 1; return on != 0; }
struct JkHit { double t = -1e9; int by = -1; };
static std::map<int, JkHit> g_jkHit;
static AirStrucPtr jk_hit_by(AirStrucPtr me, double within)
{	std::map<int, JkHit>::iterator i = g_jkHit.find(int(me->uniqueID.count)); if (i == g_jkHit.end()) return 0;
	const double t = me->timeofday * 0.01; if (t < i->second.t || t - i->second.t > within) return 0;
	AirStrucPtr s = by_id(i->second.by); return s && s->classtype && s->classtype->aerobaticfactor != AEROBATIC_LOW && is_enemy(me, s) ? s : 0; }
static bool ed_on(AirStrucPtr me)
{	if (!ed_switch() || !me || !me->classtype) return false;
	const int v = int(me->classtype->visible); return (v == int(ME109) || v == int(ME110)) && int(me->ai.combatskill) >= 30; }
static bool ed_fighter(AirStrucPtr me, AirStrucPtr o)
{	return o && o->classtype && o->classtype->aerobaticfactor != AEROBATIC_LOW && is_enemy(me, o) && !o->Status.deaded && !o->Status.deadtime; }
static double ed_now(AirStrucPtr me) { return me->timeofday * 0.01; }
static double ed_sk(AirStrucPtr me) { return double(me->ai.combatskill) / 255.0; }
static void ed_geo(AirStrucPtr me, AirStrucPtr o, double& R, double& aot, double& bata, double& lat)
{	const V3 rel = sub(pos_of(o), pos_of(me)); R = len(rel) + 0.1; const V3 v = vel_of(me), u = unit(rel);
	aot = R2D * acos(fai_max(-1.0, fai_min(1.0, -dot(unit(v), u)))); bata = dot(unit(vel_of(o)), mul(u, -1.0));
	lat = -to_body(body_of(me), rel).y; }
static void ed_sample(EdState& e, double t, double R)
{	if (e.pRt > 0.0 && t - e.pRt >= 1.0 && t - e.pRt <= 6.0) { const double r = (e.pR - R) / (t - e.pRt); e.pvc = (e.pvct > 0.0 && t - e.pvct < 4.0) ? 0.5 * (e.pvc + r) : r; e.pvct = t; e.pR = R; e.pRt = t; }
	else if (e.pRt <= 0.0 || t - e.pRt > 6.0 || t < e.pRt) { e.pR = R; e.pRt = t; } }
static bool ed_pvc_ok(const EdState& e, double t) { return e.pvct > 0.0 && t >= e.pvct && t - e.pvct < 6.0; }
static bool ed_gaining(const EdState& e, double t) { return ed_pvc_ok(e, t) && e.pvc > 2.0; }
static bool ed_threat(const EdState& e, double t)
{	return t - e.seenT < 1.0 && e.seenAot < 90.0 && e.seenBata > 0.82 && (e.seenR < 1200.0 || ed_gaining(e, t)); }
static bool ed_sees_threat(AirStrucPtr me, AirStrucPtr d)
{	if (ma_ai_los(me, d, 0, 0) != 0) return false;
	double R, aot, bata, lat; ed_geo(me, d, R, aot, bata, lat);
	std::map<int, EdState>::iterator i = g_ed.find(int(me->uniqueID.count));
	const bool gain = i != g_ed.end() && i->second.id == int(d->uniqueID.count) && ed_gaining(i->second, ed_now(me));
	return aot < 90.0 && bata > 0.82 && (R < 1200.0 || gain); }
static AirStrucPtr ed_scan(Pilot& p, AirStrucPtr me, EdState& e)
{	const double t = ed_now(me);
	AirStrucPtr cur = (e.id >= 0) ? by_id(e.id) : 0; if (cur && !ed_fighter(me, cur)) cur = 0;
	AirStrucPtr best = 0; double bR = 1e9, bA = 0, bB = 0, bL = 0;
	for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile)
	{	AirStrucPtr o = AirStrucPtr(m); if (o == me || !ed_fighter(me, o)) continue;
		const double R0 = len(sub(pos_of(o), pos_of(me))); if (R0 > 3000.0) continue;
		if (ma_ai_los(me, o, 0, 0) != 0) continue;
		double R, aot, bata, lat; ed_geo(me, o, R, aot, bata, lat);
		const bool threat = aot < 100.0 && bata > 0.7;
		if (o == cur) { e.seenT = t; e.seenR = R; e.seenAot = aot; e.seenBata = bata; e.seenLat = lat; ed_sample(e, t, R); if (ed_threat(e, t)) e.thrT = t; }
		if (threat && R < bR) { best = o; bR = R; bA = aot; bB = bata; bL = lat; } }
	if (best && best != cur && (!cur || t - e.seenT > 2.0 || bR < e.seenR - 300.0))
	{	e.id = int(best->uniqueID.count); e.pRt = -1.0; e.pvct = -1.0; e.seenT = t; e.seenR = bR; e.seenAot = bA; e.seenBata = bB; e.seenLat = bL; ed_sample(e, t, bR); cur = best; if (ed_threat(e, t)) e.thrT = t; }
	(void)p; return cur; }
static void ed_set(Pilot& p, AirStrucPtr me, EdState& e, int ph, const char* why)
{	const double t = ed_now(me);
	if (ed_tr()) fprintf(stderr, "[edef] t=%.2f id=%d v %d %d -> %d (%s) R=%.0f seen %.1f s ago aot=%.0f bata=%.0f pvc=%.1f run=%d v=%.0f agl=%.0f n=%.1f bank=%.0f\n", t, int(me->uniqueID.count), e.id, e.ph, ph, why,
	                     e.seenR, t - e.seenT, e.seenAot, R2D * acos(fai_max(-1.0, fai_min(1.0, e.seenBata))), e.pvc, int(e.run), speed(me), agl(me), overload(me), bank_deg(me));
	e.ph = ph; e.t0 = t; e.gOn = false; (void)p; }
static bool ed_take(Pilot& p, AirStrucPtr me, AirStrucPtr d, const char* why)
{	if (!ed_on(me) || !ed_fighter(me, d)) return false;
	if (p.man == M_PULLUP || p.man == M_STALL || p.man == M_TERRAIN || p.man == M_OVERSPEED || p.man == M_GAIN || p.man == M_PANIC) return false;
	EdState& e = g_ed[int(me->uniqueID.count)];
	if (e.id != int(d->uniqueID.count)) { e.id = int(d->uniqueID.count); e.pRt = -1.0; e.pvct = -1.0; }
	e.nj = 0; e.enterT = ed_now(me); e.run = false; e.ph = -1; e.calmT = -1.0;
	p.stack.clear(); set_man(p, M_EDEF); p.defending = true; p.danger_id = e.id; p.tgt = e.id; p.speedMode = 11;
	ed_set(p, me, e, ED_EXT, why); announce(me, 7);
	return true; }
static void ed_leave(Pilot& p, AirStrucPtr me, EdState& e, bool attack, const char* why)
{	if (ed_tr()) fprintf(stderr, "[edef] t=%.2f id=%d v %d OUT (%s) after %.1f s R=%.0f seen %.1f s ago pvc=%.1f v=%.0f agl=%.0f -> %s\n", ed_now(me), int(me->uniqueID.count), e.id, why,
	                     ed_now(me) - e.enterT, e.seenR, ed_now(me) - e.seenT, e.pvc, speed(me), agl(me), attack ? "energy attack" : "attack choice");
	p.defending = false; p.stack.clear();
	if (attack && by_id(e.id)) { p.tgt = e.id; set_man(p, M_EATTACK); p.subman = 0; } else { p.tgt = -1; set_man(p, M_NONE); } }
static void ed_watch(Pilot& p, AirStrucPtr me)
{	if (!ed_on(me) || (p.tick & 7) != 5) return;
	EdState& e = g_ed[int(me->uniqueID.count)];
	AirStrucPtr d = ed_scan(p, me, e);
	if (jk_on() && p.man != M_EDEF)
	{	AirStrucPtr s = jk_hit_by(me, 0.5); if (s && ed_take(p, me, s, "hit")) return; }
	if (!d || p.man == M_EDEF) return;
	const double t = ed_now(me);
	if ((p.man == M_NONE || p.man == M_ATTACK || p.man == M_EATTACK) && t - e.seenT < 60.0 + 60.0 * ed_sk(me) && t - e.seenT > 0.01 && e.seenAot < 90.0 && e.seenBata > 0.7 && e.seenR < 1800.0
	    && (!jk_on() || t - e.thrT < 60.0 + 60.0 * ed_sk(me)))
	{	ed_take(p, me, d, "he is still astern (last seen there)"); return; }
	if (t - e.seenT > 0.01 || !(e.seenAot < 90.0) || !(e.seenBata > 0.82) || !(e.seenR < 1800.0)) return;
	if (!(e.seenR < 1200.0 || ed_gaining(e, t))) return;
	ed_take(p, me, d, e.seenR < 1200.0 ? "seen astern inside 1.2 km" : "seen astern, gaining");
}
static double ed_gam(AirStrucPtr me) { const V3 v = vel_of(me); return R2D * asin(fai_max(-1.0, fai_min(1.0, v.z / (len(v) + 0.1)))); }
static void ed_bank(Pilot& p, AirStrucPtr me, double tb)
{	double d = bank_deg(me) - tb; while (d > 180.0) d -= 360.0; while (d < -180.0) d += 360.0;
	p.ail = fai_max(-1.0, fai_min(1.0, -0.04 * d)); p.rud = 0.0; }
static void ed_g(Pilot& p, AirStrucPtr me, EdState& e, double gT, double dt)
{	if (gT < -1.0) gT = -1.0; if (gT > 7.0) gT = 7.0;
	if (!e.gOn) { e.gOn = true; e.ei = p.elevO; }
	const double err = gT - overload(me);
	const double qk = 130.0 / fai_max(ias(me), 60.0), ki = fai_min(0.6, fai_max(0.08, ed_env("BOB_FAI_EDEF_KI", 0.3) * qk * qk));
	e.ei += ki * err * dt; if (e.ei > 1.0) e.ei = 1.0; if (e.ei < -0.6) e.ei = -0.6;
	p.elev = e.ei + ed_env("BOB_FAI_EDEF_KP", 0.02) * err;
	{
		const double a = aoa_deg(me), lim = 0.9 * aoa_crit_deg(me); if (a > lim && p.elev > 0.0) { p.elev -= 0.1 * (a - lim); if (e.ei > p.elev) e.ei = p.elev; } } }
static void ed_path(Pilot& p, AirStrucPtr me, EdState& e, double pd, double tb, double dt)
{	const double roll = bank_deg(me), gam = ed_gam(me);
	if (fabs(roll) > 100.0) { ed_bank(p, me, 0.0); ed_g(p, me, e, 0.5, dt); return; }
	ed_bank(p, me, tb);
	double cb = cos(roll / R2D); if (cb < 0.5) cb = 0.5;
	double gT = (cos(gam / R2D) + 0.08 * (pd - gam)) / cb;
	if (fabs(roll) > 60.0 && fabs(tb) < 60.0 && gT > 1.5) gT = 1.5;
	if (gT > 4.0) gT = 4.0;
	ed_g(p, me, e, gT, dt); }
static double ed_need(AirStrucPtr me)
{	const V3 v = vel_of(me); const double v2 = dot(v, v) + 1e-3, cg = sqrt(v.x * v.x + v.y * v.y) / sqrt(v2);
	return v2 / (9.81 * 3.0) * (1.0 - cg) - (v.z < 0.0 ? v.z : 0.0) * 1.5 + 250.0; }
static double jk_bfloor() { static const double f = getenv("BOB_FAI_JINK_BFLOOR") ? atof(getenv("BOB_FAI_JINK_BFLOOR")) : 400.0; return f; }
static double ed_hdg(AirStrucPtr me) { const V3 v = vel_of(me); return R2D * atan2(v.x, v.y); }
static void ed_fly(Pilot& p, AirStrucPtr me, double dt)
{	EdState& e = g_ed[int(me->uniqueID.count)];
	AirStrucPtr d = by_id(e.id);
	if (!d || !ed_fighter(me, d)) { ed_leave(p, me, e, false, "bandit gone"); return; }
	const double t = ed_now(me), sk = ed_sk(me), ago = t - e.seenT, a = agl(me), v = speed(me), gam = ed_gam(me);
	const double vmin = fai_max(30.0, me->classtype->minvel * 1e-4), vend = fai_min(200.0 + 20.0 * sk, 0.9 * fai_vmax(me));
	const double floorM = ed_env("BOB_FAI_EDEF_FLOOR", 900.0);
	p.speedMode = 11; p.defending = true; p.danger_id = e.id; double el = t - e.t0;
	if (ed_tr() && t - e.trT > 1.0) { e.trT = t; fprintf(stderr, "[edef] t=%.2f id=%d v %d ph=%d R=%.0f seen %.1f s ago aot=%.0f pvc=%.1f%s run=%d v=%.0f agl=%.0f gam=%.0f n=%.1f bank=%.0f elev=%.2f\n", t, int(me->uniqueID.count), e.id, e.ph,
	                                      e.seenR, ago, e.seenAot, e.pvc, ed_pvc_ok(e, t) ? "" : "(stale)", int(e.run), v, a, gam, overload(me), bank_deg(me), p.elev); }
	e.run = int(me->ai.combatskill) >= int(ed_env("BOB_FAI_EDEF_RSK", 180.0)) && !ed_gaining(e, t) && e.seenR >= 300.0 && (e.ph == ED_EXT || e.ph == ED_BUNT || e.ph == ED_DIVE);
	if (e.ph == ED_EXT || e.ph == ED_DIVE)
	{	if (ago > 60.0 + 60.0 * sk && t - e.enterT > 20.0) { ed_leave(p, me, e, false, "not seen"); return; }
		if (ago < 1.0 && e.seenR > 2500.0 && !(ed_pvc_ok(e, t) && e.pvc > 0.0)) { ed_leave(p, me, e, true, "out of his range"); return; }
		if (ago < 1.0 && e.seenAot > 110.0 && e.seenR > 1000.0) { ed_leave(p, me, e, true, "he is ahead"); return; } }
	if (jk_on() && (e.ph == ED_EXT || e.ph == ED_DIVE) && t - e.hitReactT > 4.0)
	{	AirStrucPtr s = jk_hit_by(me, 1.0);
		if (s)
		{	e.hitReactT = t;
			if (int(s->uniqueID.count) != e.id) { e.id = int(s->uniqueID.count); e.pRt = -1.0; e.pvct = -1.0; }
			p.danger_id = p.tgt = e.id; e.thrT = t;
			if (e.ph == ED_EXT && v > 1.5 * vmin && v < vend - 20.0 && a > ed_need(me) + jk_bfloor() + 500.0 && gam > -15.0)
			{	e.bgam = -(30.0 + 10.0 * sk); ed_set(p, me, e, ED_BUNT, "hit: bunt away"); ed_bank(p, me, 0.0); ed_g(p, me, e, -(0.8 + 0.2 * sk), dt); return; }
			if (v > 110.0)
			{	e.side = ago < 3.0 && fabs(e.seenLat) > 0.1 * e.seenR ? (e.seenLat > 0.0 ? 1 : -1) : (bank_deg(me) >= 0.0 ? 1 : -1); e.nj = 0;
				ed_set(p, me, e, ED_BREAK, "hit: break"); el = 0.0; } } }
	if (jk_on() && e.ph == ED_EXT && ago < 1.0)
	{	if (ed_threat(e, t) || e.seenAot <= 100.0) e.calmT = -1.0;
		else { if (e.calmT < 0.0) e.calmT = t; if (t - e.calmT >= 3.0 && e.seenR > 600.0) { ed_leave(p, me, e, true, "seen off my tail"); return; } } }
	const bool close = ago < 1.0 && e.seenBata > 0.966 && (e.ph == ED_EXT ? e.seenR < 600.0 : (e.seenR < 350.0 && e.seenBata > 0.985));
	if (jk_on() && e.ph == ED_EXT && close && !e.run && v > 1.5 * vmin && v < vend - 20.0 && a > ed_need(me) + jk_bfloor() + 500.0 && gam > -15.0 && t - e.buntLast > 10.0)
	{
		e.bgam = -(30.0 + 10.0 * sk); ed_set(p, me, e, ED_BUNT, "close, nose on: bunt away"); ed_bank(p, me, 0.0); ed_g(p, me, e, -(0.8 + 0.2 * sk), dt); return; }
	if ((e.ph == ED_EXT || e.ph == ED_BUNT || e.ph == ED_DIVE) && close && !e.run && el > (e.ph == ED_EXT ? 2.0 : 0.5) && v > ed_env("BOB_FAI_EDEF_VJ", 85.0))
	{	e.side = fabs(e.seenLat) > 0.1 * e.seenR ? (e.seenLat > 0.0 ? 1 : -1) : (bank_deg(me) >= 0.0 ? 1 : -1); e.nj = 0;
		if (e.ph != ED_EXT) e.buntLast = t;
		ed_set(p, me, e, ED_BREAK, "close, nose on, not running"); el = 0.0; }
	switch (e.ph)
	{	case ED_BREAK: case ED_JINK:
		{	const char* why = 0;
			const bool jk = jk_on();
			if (el >= (jk ? 2.5 : 0.8) && ago < 1.0 && (e.seenAot > 120.0 || (e.seenAot > 60.0 && e.seenBata < 0.94))) why = "his nose off me";
			else if (el >= (jk ? 2.0 : 1.5) && ago < 1.0 && e.seenR < 450.0 && e.seenBata > 0.9945 && v > ed_env("BOB_FAI_EDEF_VJ", 85.0) && e.nj < 3)
			{	e.side = -e.side; e.nj++; ed_set(p, me, e, ED_JINK, "he holds his firing position: out of plane"); break; }
			else if (el >= (e.ph == ED_JINK ? (jk ? 3.5 : 2.5) : (jk ? 6.0 : 4.0))) why = "time";
			else if (el >= 1.0 && v < ed_env("BOB_FAI_EDEF_VJ", 85.0)) why = "slow: unload";
			if (why) { ed_set(p, me, e, ED_EXT, why); break; }
			double n = overload(me); if (n < 1.5) n = 1.5;
			double c = (cos(gam / R2D) - 0.08 * gam) / n; if (c > 0.9) c = 0.9; if (c < -0.17) c = -0.17;
			double bank = R2D * acos(c); if (a > 2500.0 && bank < 60.0) bank = 60.0;
			const double tb = e.side * bank; ed_bank(p, me, tb);
			double gl = ::bdg_g_limit(me); if (gl > 7.0 || gl <= 0.0) gl = 7.0;
			double gT = gl * (0.7 + 0.3 * sk);
			double dr = bank_deg(me) - tb; while (dr > 180.0) dr -= 360.0; while (dr < -180.0) dr += 360.0;
			if (fabs(dr) > 15.0) { double cr = fabs(cos(bank_deg(me) / R2D)); if (cr < 0.4) cr = 0.4; if (gT > 1.0 / cr) gT = 1.0 / cr; }
			ed_g(p, me, e, gT, dt);
			return; }
		case ED_BUNT:
		{	const char* why = 0;
			if (a < ed_need(me) + (jk_on() ? jk_bfloor() : floorM)) why = "height"; else if (v > vend) why = "speed"; else if (el > 25.0) why = "time";
			if (why) { e.buntLast = t; ed_set(p, me, e, ED_EXT, why); break; }
			if (gam <= e.bgam || el > 10.0) { ed_set(p, me, e, ED_DIVE, "dive angle"); break; }
			if (fabs(bank_deg(me)) > 100.0) { ed_bank(p, me, 0.0); ed_g(p, me, e, 0.5, dt); return; }
			ed_bank(p, me, 0.0); ed_g(p, me, e, jk_on() ? -(0.8 + 0.2 * sk) : -(0.5 + 0.5 * sk), dt);
			return; }
		case ED_DIVE:
		{	const char* why = 0;
			if (a < ed_need(me) + (jk_on() ? jk_bfloor() : floorM)) why = "height"; else if (v > vend) why = "speed"; else if (ago < 1.0 && e.seenR > 1800.0 && !(ed_pvc_ok(e, t) && e.pvc > 0.0)) why = "out of his range";
			else if (el > 25.0) why = "time";
			if (why) { e.buntLast = t; ed_set(p, me, e, ED_EXT, why); break; }
			ed_path(p, me, e, e.bgam, 0.0, dt);
			return; }
		default: break; }
	if (e.ph != ED_EXT) return;
	if (ago < 1.0 && e.seenAot < 50.0 && e.seenBata > 0.5 && e.seenR > 150.0 && e.seenR < 1200.0 && a > 1800.0 && a > ed_need(me) + floorM + 600.0 && gam > -15.0 && v > 1.5 * vmin && v < vend - 20.0 && t - e.buntLast > 20.0)
	{	e.bgam = -(30.0 + 10.0 * sk); ed_set(p, me, e, ED_BUNT, "astern in range, height below"); ed_bank(p, me, 0.0); ed_g(p, me, e, jk_on() ? -(0.8 + 0.2 * sk) : -(0.5 + 0.5 * sk), dt); return; }
	const bool gain = ed_gaining(e, t), jk = jk_on();
	if (!jk && ago > 3.0 && ago < 120.0 && t - e.chkT > 17.0 - 6.0 * sk) { e.chkT = t; e.ws = -e.ws; e.wt = t; }
	if (jk && ago > 3.0 && t - e.thrT < 60.0 + 60.0 * sk && t - e.chkT > 20.0) { e.chkT = t; e.ws = -e.ws; e.wt = t; e.chkHdg = ed_hdg(me); e.chkDone = false; }
	if (jk && !e.chkDone) { double dh = ed_hdg(me) - e.chkHdg; while (dh > 180.0) dh -= 360.0; while (dh < -180.0) dh += 360.0; if (fabs(dh) >= 40.0) e.chkDone = true; }
	const bool chk = jk ? (!e.chkDone && t - e.chkT < 8.0 && e.seenT < e.chkT && v > 100.0) : (t - e.chkT < 5.0 && e.seenT < e.chkT && v > ed_env("BOB_FAI_EDEF_CHKV", 140.0));
	const bool hard = v > 100.0 && ((!jk && !e.run && gain && ago < 4.0 + 4.0 * sk && e.seenR < ed_env("BOB_FAI_EDEF_HWR", 600.0)) || chk);
	if (hard != e.rock) { e.rock = hard; if (ed_tr()) fprintf(stderr, "[edef] t=%.2f id=%d v %d WEAVE %s seen %.1f s ago R=%.0f pvc=%.1f run=%d v=%.0f agl=%.0f\n", t, int(me->uniqueID.count), e.id, hard ? (chk ? "check six" : "hard") : "soft", ago, e.seenR, e.pvc, int(e.run), v, a); }
	if (!chk && t - e.wt >= (hard ? 2.5 + 1.0 * (1.0 - sk) : 2.0 + 2.0 * (1.0 - sk))) { e.ws = -e.ws; e.wt = t; }
	const double bank = jk ? (chk ? 60.0 * e.ws : 0.0) : (hard ? 70.0 : 20.0 + 20.0 * sk) * e.ws;
	double pd = a > 2500.0 ? -8.0 : a > 1600.0 ? -4.0 : a > 1200.0 ? -1.0 : a > floorM + 100.0 ? 0.0 : 3.0;
	if (gain && ago < 8.0 && a > floorM + 300.0 && pd > -6.0) pd = -6.0;
	if (v < 2.0 * vmin && pd > 0.0) pd = 0.0;
	if (v < 2.0 * vmin && a > 1600.0) pd = -8.0;
	ed_path(p, me, e, pd, bank, dt);
 }
void jk_note_hit(AirStrucPtr trg, AirStrucPtr by) { if (trg && by && trg != by) { JkHit& h = g_jkHit[int(trg->uniqueID.count)]; h.t = trg->timeofday * 0.01; h.by = int(by->uniqueID.count); } }
static bool ed_eatt(AirStrucPtr me, AirStrucPtr t) { return ed_on(me) && ed_fighter(me, t); }

#include "FIGHTAI_CTRLDMG.INC"
static void one_tick(Pilot& p, AirStrucPtr me, double dt)
{	p.tick++; pma_tick(p, me, dt);
	p.danger -= 0.01; if (p.danger < 0.0) p.danger = 0.0; p.oldDan -= 0.005; if (p.oldDan < 0.0) p.oldDan = 0.0;
	{
		AirStrucPtr h = Manual_Pilot.ControlledAC2;
		static const bool s_seatHuman = env_on("BOB_AI_SEAT_HUMAN");
		if (h && (!getenv("BOB_AI_PILOT") || s_seatHuman) && h->nationality != me->nationality && !h->Status.deaded && !h->Status.deadtime && h->fly.pModel)
		{	const V3 rel = sub(pos_of(me), pos_of(h)); const double r = len(rel);
			if (r < 1500.0 && (!jk_on() || !ed_on(me) || ma_ai_los(me, h, 0, 0) == 0)) inc_danger(me, h, dot(body_of(h).f, unit(rel)), r); } }
	if ((p.tick & 7) == 0 && p.man != M_PULLUP && p.man != M_GAIN) set_priorities(p, me);
	if ((p.tick & 7) == 3) learn_check(p, me);
	{
		static const bool s_sd = env_on("BOB_TRACE_SABDEF");
		if (s_sd && (p.tick & 7) == 0 && me->classtype && int(me->classtype->visible) == int(F86))
		{	for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile)
			{	AirStrucPtr o = AirStrucPtr(m); if (!is_enemy(me, o) || !o->classtype || o->Status.deaded || o->Status.deadtime) continue;
				const V3 rel = sub(pos_of(me), pos_of(o)); const double r = len(rel); if (r > 2000.0) continue;
				const double cv = dot(body_of(o).f, unit(rel)); if (cv < 0.7) continue;
				const V3 mb = to_body(body_of(me), sub(pos_of(o), pos_of(me)));
				std::map<int, Pilot>::iterator oi = g_p.find(int(o->uniqueID.count)); AirStrucPtr w = pair_wingman(me);
				fprintf(stderr, "[sabdef] t=%.1f id=%d sk=%d man=%d def=%d tgt=%d mntime=%.1f danger=%.2f old=%.3f did=%d att=%d typ=%d r=%.0f cosv=%.2f hisx=%.2f los=%d wing=%.0f ias=%.0f\n",
					me->timeofday * 0.01, int(me->uniqueID.count), p.Skill, p.man, int(p.defending), p.tgt, p.mn_time, p.danger, p.oldDan, p.danger_id, int(o->uniqueID.count),
					oi != g_p.end() ? int(oi->second.blTyp) : -1, r, cv, unit(mb).x, ma_ai_los(me, o, 0, 0), w ? len(sub(pos_of(w), pos_of(me))) : -1.0, ias(me)); } } }
	{	const double v = speed(me); p.fwdAcc = p.lastV > 0.0 ? (v - p.lastV) / dt : 0.0; p.lastV = v; }
	if (!no_refstall())
	{	const double crit = ref_critx() * aoa_crit_deg(me), aoa = aoa_ref(p, me), a = agl(me);
		if (a > 8.0 && !no_reflim())
		{	if (aoa > crit - 2.0) increment(me, 0.0, 0.05 * (crit - 2.0 - aoa));
			if (aoa < -5.0) increment(me, 0.0, 0.05 * (-5.0 - aoa)); }
		const int m = p.man;
		const bool frequent = m == M_ATTACK || m == M_EATTACK || m == M_BPASS || m == M_REJOIN || m == M_FOLLOW || m == M_SPREAD || m == M_COVER || m == M_FOLLOWME;
		const bool stallable = !(m == 44 || m == 1 || m == 48 || m == 0 || m == 26 || m == 69 || m == 64 || m == 43 || m == 50 || m == 51 || m == 52 || m == 47 || m == 71 || m == 72 || m == 102);
		if ((frequent || (p.tick & 3) == 0) && p.mn_time > 10.0 && aoa > crit + 5.0 && stallable && a > 5.0)
		{	if (tr()) fprintf(stderr, "[fai] id=%d stall recovery from man=%d (aoa=%.0f crit=%.0f ias=%.0f)\n", int(me->uniqueID.count), m, aoa, crit, ias(me));
			set_man(p, M_STALL); p.elev = p.ail = 0.0; } }
	{
		static const bool s_oso = env_on("BOB_FAI_OVERSPEED_OLD");
		if (!s_oso)
		{	if (p.cCoeff <= 0.0) { p.cCoeff = 0.01 * p.courage + p.rng.u(0.93, 0.98); if (p.cCoeff > 1.01) p.cCoeff = 1.01; }
			const double vg = me->classtype->maxdivevel * 1e-4, vmax = fai_vmax(me), v = speed(me);
			if (v > vg * 0.85) { p.speedMode = 7; p.constPower = 0.78; }
			if (v > vmax * p.cCoeff) { p.speedMode = 8; if (p.man != M_OVERSPEED) { push_cur(p); set_man(p, M_OVERSPEED);
				if (tr()) fprintf(stderr, "[fai] id=%d overspeed v=%.0f vmax=%.0f M=%.3f\n", int(me->uniqueID.count), v, vmax, double(me->fly.pModel->Inst.I_MachNo)); } } } }
	AirStrucPtr t = by_id(p.tgt);
	if (t && !is_enemy(me, t)) t = 0;
	if (yalu_check(p, me, t)) t = 0;
	else if (red_check(p, me, t)) t = 0;
	ed_watch(p, me);
	switch (p.man)
	{	case M_NONE:
			p.tgt = pick_target(p, me); t = by_id(p.tgt);
			if (t && bl_on(p) && !(pair_leader(me) && !getenv("BOB_FAI_NOWING")))
			{	const bool bomber = t->classtype && t->classtype->aerobaticfactor == AEROBATIC_LOW;
				const double y = bl_yalu_km(pos_of(me));
				if (!p.blHome && y < 1e8 && y > p.blDepth) { p.blHome = true; bl_event(p, me, BL_DEPTH); }
				bl_look(p, me); double dn; bl_nearest_seen(p, me, dn);
				if (p.blHome)
				{	int k; if (bl_safe(p, me) && bl_wp_over_yalu(me, k)) { p.tgt = -1; p.blBreak = true; p.speedMode = 6; bl_event(p, me, BL_SAFE); }
					else bl_run(p, me, BL_HOME_RUN);
					break; }
				if (!bomber && !(bl_seen(p, int(t->uniqueID.count), me->timeofday * 0.01) && bl_advantage(me, t)))
				{	if (dn < 8000.0) bl_run(p, me, BL_AVOID_RUN);
					else { p.tgt = -1; p.blBreak = true; p.speedMode = 6; bl_event(p, me, BL_AVOID_ROUTE); }
					break; }
				p.blFiredAtk = false; }
			if (t && pair_leader(me) && !getenv("BOB_FAI_NOWING"))
			{	p.stack.clear(); p.airClient = int(pair_leader(me)->uniqueID.count); wingman_attacks(p); break; }
			if (t && bpass_on() && is_bomber(t) && !is_bomber(me)) { p.stack.clear(); p.bpInit = false; set_man(p, M_BPASS); break; }
			if (t)
			{	p.stack.clear(); const double r0 = len(sub(pos_of(t), pos_of(me)));
				set_man(p, ed_eatt(me, t) || (!bgun_on(me, t) && me->classtype->maxvel * 0.94 > t->classtype->maxvel && (r0 > 1000.0 || speed(me) > speed(t) + 10.0 || jet_v_prop(me, t))) || sabre_v_mig(me, t) ? M_EATTACK : M_ATTACK); p.subman = 0;
				if (p.man == M_ATTACK && bdg_tact_path_on(1) && bdg_tact_burnt(me, 1)) { set_man(p, M_EATTACK); if (getenv("BOB_TRACE_TACT")) fprintf(stderr, "[tact] t=%.1f id=%d ADAPT fai picks the energy fight, not the burnt turning fight\n", double(mobileitem::timeofday) * 0.01, int(me->uniqueID.count)); }
				 if (p.man == M_EATTACK) announce(me, 7); }
			else p.speedMode = 6;
			break;
		case M_ATTACK:
			if (p.snapT >= 0.0)
			{	p.snapT -= dt; if (!t || p.snapT < 0.0 || len(sub(pos_of(t), pos_of(me))) > (learn_on(me) ? 1500.0 : 800.0)) { p.snapT = -1.0; p.tgt = -1; pop(p); break; } }
			if (!t) { p.tgt = -1; p.stack.clear(); set_man(p, M_NONE); break; }
			if (bpass_on() && is_bomber(t) && !is_bomber(me) && p.snapT < 0.0 && !p.defending) { p.stack.clear(); p.bpInit = false; set_man(p, M_BPASS); break; }
			if (bl_on(p) && p.snapT < 0.0 && bl_breakoff(p, me, t, dt)) break;
			if (p.snapT < 0.0 && learn_chase_off(p, me, t)) break;
			if (p.snapT < 0.0 && !p.defending && (jet_v_prop(me, t) || sabre_v_mig(me, t))) { p.stack.clear(); set_man(p, M_EATTACK); p.subman = 0; break; }
			if ((p.tick % 77) == 0 && t->AircraftDamaged() && p.rng.i(0, 1000) < 40 * (p.Skill + 1)) { p.tgt = -1; p.stack.clear(); set_man(p, M_NONE); break; }
			if ((p.tick % 64) == 0 && !bgun_on(me, t))
			{	const double de = (energy(t) - energy(me)) * 0.1019; const V3 vb = unit(to_body(body_of(me), sub(pos_of(t), pos_of(me))));
				if (470.0 + vb.x * 120.0 - de < 0.0) { if (tr()) fprintf(stderr, "[fai] id=%d to energy fight (dE=%.0f)\n", int(me->uniqueID.count), de); p.stack.clear(); set_man(p, M_EATTACK); p.subman = 0; announce(me, 7); break; } }
			{
				if ((p.tick % 64) == 32 && p.snapT < 0.0 && !p.defending && bdg_tact_path_on(1) && bdg_tact_burnt(me, 1))
				{	if (getenv("BOB_TRACE_TACT")) fprintf(stderr, "[tact] t=%.1f id=%d ADAPT fai turning fight -> energy fight\n", double(mobileitem::timeofday) * 0.01, int(me->uniqueID.count));
					p.stack.clear(); set_man(p, M_EATTACK); p.subman = 0; break; } }
			fighter_vs_fighter(p, me, t, dt);
			if (p.man == M_ATTACK)
			{	const double aoa = aoa_deg(me), crit = aoa_crit_deg(me);
				if (aoa > crit - 1.0 && agl(me) > 15.0) increment(me, 0.0, 0.01 * (crit - 1.0 - aoa));
				if (p.mn_time > 100.0) { p.tgt = -1; pop(p); } }
			break;
		case M_BPASS:
			if (!t || !is_bomber(t)) { p.tgt = -1; p.stack.clear(); p.bpInit = false; set_man(p, M_NONE); break; }
			bomber_pass(p, me, t, dt);
			break;
		case M_EATTACK:
			if (!t) { p.tgt = -1; p.stack.clear(); set_man(p, M_NONE); break; }
			if (bpass_on() && is_bomber(t) && !is_bomber(me) && !p.defending) { p.stack.clear(); p.bpInit = false; set_man(p, M_BPASS); break; }
			if (bl_on(p) && bl_breakoff(p, me, t, dt)) break;
			if (learn_chase_off(p, me, t)) break;
			if ((p.tick % 37) == 0 && t->AircraftDamaged() && p.rng.i(0, 100) < 20 * (p.Skill + 1)) { p.tgt = -1; p.stack.clear(); set_man(p, M_NONE); break; }
			good_fighter_vs_fighter(p, me, t, dt);
			break;
		case M_FOLLOW: case M_COVER: case M_SPREAD:
		{	AirStrucPtr L = by_id(p.airClient);
			if (!L || L->Status.deaded || L->Status.deadtime) { p.airClient = -1; set_man(p, M_NONE); break; }
			Pilot& lq = leader_state(L); AirStrucPtr ld = by_id(lq.danger_id);
			if (ld && (ld->Status.deaded || ld->Status.deadtime || ld->nationality == me->nationality)) ld = 0;
			const Body b = body_of(me); const Body lb = body_of(L);
			if (!ref_wing())
			{	ld = 0; AirStrucPtr se = 0; double sr = 700.0;
				for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile)
				{	AirStrucPtr o = AirStrucPtr(m); if (!is_enemy(me, o)) continue;
					const V3 rd = sub(pos_of(o), pos_of(me)); const double r = len(rd);
					if (r < sr && unit(to_body(b, rd)).x > 0.966) { sr = r; se = o; } }
				if (!se && learn_on(me))
				{	double bd = 1500.0;
					for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile)
					{	AirStrucPtr o = AirStrucPtr(m); if (!is_enemy(me, o) || !bl_is_mig(o)) continue;
						const V3 rd = sub(pos_of(o), pos_of(L)); const double r = len(rd);
						if (r < bd && dot(lb.f, unit(rd)) < -0.7 && dot(body_of(o).f, unit(mul(rd, -1.0))) > 0.8) { bd = r; se = o; } }
					if (se && learn_tr() && me->timeofday * 0.01 - p.lnSixT > 20.0) { p.lnSixT = me->timeofday * 0.01; fprintf(stderr, "[learn1] t=%.1f id=%d clears the six of %d: %d at %.0f m\n", me->timeofday * 0.01, int(me->uniqueID.count), int(L->uniqueID.count), int(se->uniqueID.count), bd); } }
				if (se) { p.tgt = int(se->uniqueID.count); push_cur(p); set_man(p, M_ATTACK); p.snapT = 3.0; break; } }
			if (p.man == M_SPREAD && ld)
			{	if (ld) { const V3 rd = sub(pos_of(ld), pos_of(me)); const double dd = len(rd);
					if (lq.danger >= 0.5 || (dd < 1000.0 && unit(to_body(b, rd)).x > -0.33) || dd < 500.0) { p.tgt = int(ld->uniqueID.count); push_cur(p); set_man(p, M_ATTACK); break; } } }
			else if (ld && lq.danger >= 0.8 - p.Skill * (p.man == M_COVER ? 0.25 : 0.2)) { p.tgt = int(ld->uniqueID.count); set_man(p, M_ATTACK); break; }
			V3 w = sub(pos_of(L), pos_of(me));
			if (p.man == M_SPREAD && !ref_wing() && learn_on(me))
			{	const double sd = p.spread.y < 0.0 ? -1.0 : 1.0; p.spread = v3(-141.0, 141.0 * sd, 0.0); p.followOff = v3(141.0, -141.0 * sd, 0.0); }
			if (p.man != M_FOLLOW)
			{	const V3 hf = unit(v3(lb.f.x, lb.f.y, 0.0)), hl = v3(-hf.y, hf.x, 0.0);
				static const bool s_wso = !env_on("BOB_FAI_WINGSTEER");
				const double ax = (s_wso || ref_wing()) ? p.spread.x : 0.0;
				w = add(w, add(add(mul(hf, ax), mul(hl, p.spread.y)), v3(0, 0, p.spread.z))); }
			const V3 vb = to_body(b, w); const double dist = len(vb);
			attack_turn1(p, me, unit(vb), dist, dt, 10.0 + p.Skill * 8.0);
			p.speedMode = agl(me) > (p.man == M_COVER ? 20.0 : 50.0) ? 1 : 6; p.tail = p.airClient; p.tailOffV = mul(p.followOff, -1.0);
			const double far = p.man == M_SPREAD ? 4500.0 : 600.0 + unit(vb).x * (p.man == M_COVER ? 500.0 : 400.0);
			if (dist > far) { push_cur(p); push_m(p, M_REJOIN); pop(p); }
			break; }
		case M_FOLLOWME:
		{	AirStrucPtr L = by_id(p.airClient);
			if (!L || L->Status.deaded || L->Status.deadtime) { p.airClient = -1; p.intent = 0; set_man(p, M_NONE); break; }
			p.intentT -= dt; p.intentAge += dt;
			if (p.intentT <= 0.0) { if (tr()) fprintf(stderr, "[fai] id=%d follow-me %d over (%.0f m from %d)\n", int(me->uniqueID.count), p.intent, len(sub(pos_of(L), pos_of(me))), p.airClient);
				p.intent = 0; p.stack.clear(); set_man(p, M_NONE); break; }
			V3 lv = unit(vel_of(L)); V3 lr = cross(lv, v3(0, 0, 1)); lr = len(lr) < 1e-6 ? body_of(L).r : unit(lr);
			V3 st = sub(pos_of(L), add(mul(lv, 150.0), mul(lr, 60.0 * p.intentSide)));
			const double k = p.intentAge < 1.5 ? 1.0 : p.intentAge < 4.0 ? (4.0 - p.intentAge) / 2.5 : 0.0;
			V3 ant = v3(0, 0, 0);
			switch (p.intent)
			{	case 1: ant = mul(lr, -250.0); break; case 2: ant = mul(lr, 250.0); break;
				case 3: ant = v3(0, 0, -350.0); break; case 4: ant = v3(0, 0, 300.0); break;
				case 5: ant = mul(lr, 250.0 * p.intentRev); break; default: break; }
			st = add(st, mul(ant, k));
			const V3 vb = to_body(body_of(me), sub(st, pos_of(me))); const double dist = len(vb);
			attack_turn1(p, me, unit(vb), dist, dt, 10.0 + p.Skill * 8.0);
			p.speedMode = (p.intent == 6 || (dist > 300.0 && vb.x > 0.0)) ? 9 : (agl(me) > 50.0 ? 1 : 6);	 p.tail = p.airClient; p.tailOffV = v3(-150.0, 60.0 * p.intentSide, 0.0);
			if ((tr() || getenv("BOB_TRACE_RCMD")) && int(p.intentAge / 2.0) != int((p.intentAge - dt) / 2.0))
				fprintf(stderr, "[followme] id=%d t=%.0f intent=%d from-leader=%.0f m to-station=%.0f m leader-bank=%.0f my-bank=%.0f alt=%.0f/%.0f v=%.0f/%.0f\n", int(me->uniqueID.count), p.intentAge, p.intent,
					len(sub(pos_of(L), pos_of(me))), dist, bank_deg(L), bank_deg(me), pos_of(L).z, pos_of(me).z, speed(L), speed(me));
			break; }
		case M_TERRAIN:
		{	if (p.first) p.terrSide = p.rng.i(0, 1) ? 1.0 : -1.0;
			const Body b = body_of(me); const V3 v = vel_of(me);
			p.speedMode = (speed(me) >= me->classtype->maxdivevel * 1e-4 * 0.7 && pitch_deg(me) <= 0.0) ? 8 : 11;
			const double L = 3000.0, pr = fai_min(pitch_deg(me), 15.0) / R2D;
			V3 hf = v3(b.f.x, b.f.y, 0.0); hf = len(hf) < 1e-6 ? v3(1, 0, 0) : unit(hf); const V3 hl = v3(-hf.y, hf.x, 0.0);
			const V3 fw = add(mul(hf, cos(pr)), v3(0, 0, sin(pr))), up = add(mul(hf, -sin(pr)), v3(0, 0, cos(pr))), P = pos_of(me);
			const double c35 = cos(35.0 / R2D), s35 = sin(35.0 / R2D);
			const double h0 = ray_hit(P, add(P, add(mul(fw, L), mul(up, -100.0))));
			const double hL = ray_hit(P, add(P, mul(add(mul(hf, c35), mul(hl, s35)), L))), hR = ray_hit(P, add(P, mul(add(mul(hf, c35), mul(hl, -s35)), L)));
			const double f0 = h0 < 0 ? 1.0 : h0, fL = hL < 0 ? 1.0 : hL, fR = hR < 0 ? 1.0 : hR;
			const bool clear = h0 < 0 && hL < 0 && hR < 0;
			p.rud = 0.0;
			if (clear)
			{	double e = p.elev; const double pd = pitch_deg(me);
				if (!(pd > 20.0)) e = (speed(me) / fai_max(30.0, me->classtype->minvel * 1e-4) * 140.0 - 50.0 - pd * 20.0) * 0.004;
				else e -= (pd - 20.0) * 0.1 * dt;
				p.elev = e + 0.5 * wref(me).y;
				if (v.z < 0.0 || p.elev <= 0.05 || p.mn_time > 0.75)
				{	if (p.mn_time > 3.0) p.ail = -0.04 * bank_deg(me);
					if (p.tgt < 0 && p.danger_id < 0) pop(p); else if (p.tgt < 0) { if (p.mn_time > 2.0) pop(p); } else pop(p);
					if (p.man != M_TERRAIN) break; } }
			else
			{	const double side = f0 >= 1.0 ? 0.0 : (fL > fR ? -1.0 : fR > fL ? 1.0 : p.terrSide);
				double k = (30.0 - pitch_deg(me)) / 10.0; if (k > 1.0) k = 1.0; if (k < -0.3) k = -0.3;
				p.ail = -0.04 * (bank_deg(me) - 45.0 * side); p.elev = 0.8 * k; p.mn_time = 0.0; }
			if (p.mn_time > 27.0) pop(p);
			break; }
		case M_REJOIN:
		{	AirStrucPtr L = by_id(p.airClient);
			if (!L || L->Status.deaded || L->Status.deadtime) { p.airClient = -1; set_man(p, M_NONE); break; }
			const Body b = body_of(me); V3 lv = unit(vel_of(L));
			V3 lr = unit(cross(lv, v3(0, 0, 1))); if (len(cross(lv, v3(0, 0, 1))) < 1e-6) lr = body_of(L).r;
			V3 lu = cross(lr, lv); { const double a = 4.0 / R2D; const V3 f2 = add(mul(lv, cos(a)), mul(lu, sin(a))); lu = cross(lr, f2); lv = f2; }
			const V3 o = v3(p.followOff.x + 300.0, p.followOff.y, p.followOff.z);
			const V3 st = sub(pos_of(L), add(add(mul(lv, o.x), mul(lr, o.y)), mul(lu, o.z)));
			const V3 vb = to_body(b, sub(st, pos_of(me))); const double dist = len(vb);
			far_turn(p, me, unit(vb), 7.0);
			p.speedMode = ((energy(me) - energy(L)) * 0.1019 < -50.0 + p.followOff.z) ? 9 : 1; p.tail = p.airClient; p.tailOffV = mul(p.followOff, -1.0);
			if (!(dist < 500.0 + unit(vb).x * 200.0))
			{	const double aoa = aoa_deg(me); if (aoa > 12.0 && agl(me) > 15.0) increment(me, 0.0, 12.0 - aoa);
				if (p.mn_time > 30.0 && (unit(vb).x < 0.0 || dist > 10000.0)) pop(p); }
			else pop(p);
			break; }
		case M_TURN:
		{	p.speedMode = 6; double dA = bank_deg(me);
			if (!(overload(me) < 1.0 / fabs(cos(dA / R2D)))) p.elev -= 1.0 * dt; else p.elev += 1.0 * dt;
			if (!(dA > 0.0)) dA -= 310.0; else dA -= 50.0; if (dA < -180.0) dA += 360.0;
			p.ail = -0.01 * dA; p.rud = 0.0;
			if (p.mn_time > 5.0) pop(p);
			break; }
		case M_STALL:
		{	p.speedMode = 6; p.elev = 0.0; p.ail = 0.0;
			p.rud = !(wref(me).z > 0.0) ? -1.0 : 1.0;
			const double crit = ref_critx() * aoa_crit_deg(me), aoa = aoa_deg(me);
			if (aoa > crit - 4.0) increment(me, 0.0, 0.01 * (crit - 4.0 - aoa));
			if (aoa < -5.0) increment(me, 0.0, 0.01 * (-5.0 - aoa));
			if (aoa < crit - 1.0) { p.rud = 0.0; pop(p); }
			else if (p.mn_time > 14.0 - p.Skill * 4.0 || agl(me) < 50.0) { p.rud = 0.0; pop(p); }
			break; }
		case M_PULLUP:
		{	p.speedMode = (!(speed(me) < me->classtype->maxdivevel * 1e-4 * 0.7) && !(pitch_deg(me) > 8.0)) ? 8 : 11;
			p.ail = -0.04 * bank_deg(me); p.rud = 0.0;
			p.elev = 1.0 + 0.3 * wref(me).y; if (p.elev < 0.0) p.elev = 0.0;
			const double aoa = aoa_deg(me); if (aoa > 15.0) increment(me, 0.0, (15.0 - aoa) * 0.5 * dt);
			{
				static const bool s_pao = env_on("BOB_FAI_PULLAOA_OLD");
				const double lim = fai_min(15.0, aoa_crit_deg(me) - 1.0);
				if (!s_pao && aoa > lim) { p.elev -= 0.25 * (aoa - lim); if (p.elev < 0.0) p.elev = 0.0; }
				{ const double lr = ground_roll_aoa(p, me); if (lr >= 0.0 && aoa > lr) { p.elev -= 0.25 * (aoa - lr); if (p.elev < 0.0) p.elev = 0.0; } } }
			static const bool s_go = env_on("BOB_FAI_GAIN_OLD");
			if (!s_go && agl(me) < 10.0 && me->fly.pModel->Vel.y < 0.0) me->fly.pModel->Vel.y *= 0.9;
			if (vel_of(me).z > 1.0) { const bool again = !s_go && !(speed(me) > me->classtype->minvel * 1e-4 * 1.3) && !(agl(me) > 50.0);
				push_m(p, again ? M_PULLUP : M_GAIN); pop(p); }
			else if (p.mn_time > 25.0) pop(p);
			break; }
		case M_GAIN:
		{	p.speedMode = 11; p.ail = -0.04 * bank_deg(me); p.rud = 0.0;
			static const bool s_go = env_on("BOB_FAI_GAIN_OLD");
			const double pt = pitch_deg(me);
			if (s_go) p.elev = pt > 25.0 ? p.elev - 1.0 * dt : 0.3;
			else
			{	p.speedMode = 9; double dA = p.elev;
				if (!(pt > 25.0)) dA = (speed(me) / (me->classtype->minvel * 1e-4) * 140.0 - 50.0 - pt * 15.0) * 0.004;
				else dA -= (pt - 25.0) * 0.1 * dt;
				p.elev = dA + 0.5 * wref(me).y; }
			const double a = agl(me); if (a > 150.0 || (p.mn_time > 2.0 && a > 100.0) || p.mn_time > 3.0) pop(p);
			break; }
		case M_OVERSPEED:
		{	p.speedMode = 8; p.ail = -0.04 * bank_deg(me); p.rud = 0.0;
			double dA = -(vel_of(me).z / (fabs(speed(me)) + 1.0) + 0.07); if (dA < -0.0075) dA = -0.0075;
			p.elev = p.elev * 0.9 + dA * 0.1 + 0.25 * wref(me).y;
			if (!ground_roll_old() && p.elev > 0.0)
			{
				const double a = aoa_deg(me), lh = fai_min(15.0, aoa_crit_deg(me) - 1.0), lr = ground_roll_aoa(p, me), lim = lr >= 0.0 ? fai_min(lr, lh) : lh;
				if (a > lim) { p.elev -= 0.25 * (a - lim); if (p.elev < 0.0) p.elev = 0.0; } }
			if (speed(me) < fai_vmax(me) * 0.93) { p.speedMode = 7; p.constPower = 0.87; pop(p); }
			break; }
		case M_EDEF: ed_fly(p, me, dt); break;
		case M_PANIC: pma_panic_fly(p, me, dt); break;
		default:
			if (!defence_case(p, me, by_id(p.danger_id), dt)) pop(p);
			break; }
	{
		static const bool s_lso = env_on("BOB_FAI_LOWSPLIT_OLD");
		const bool rollaway = fabs(bank_deg(me)) > 60.0 && p.ail * bank_deg(me) > 0.2 && p.man != M_PULLUP && p.man != M_STALL && p.man != M_TERRAIN;
		if (!s_lso && p.man != M_PULLUP && p.man != M_STALL && ((p.elev > 0.0 && fabs(bank_deg(me)) > 100.0) || rollaway) && pitch_deg(me) < 20.0)
		{	const double v = speed(me), vmin = fai_max(30.0, me->classtype->minvel * 1e-4); double n = (v / vmin) * (v / vmin); if (n > 6.0) n = 6.0;
			const double need = (n > 1.2 ? 2.0 * v * v / (G0 * (n - 1.0)) : 1e9) + 3.0 * fai_max(0.0, -vel_of(me).z) + 150.0;
			if (agl(me) < need)
			{	if (tr() && !p.lowSplit) fprintf(stderr, "[fai] id=%d no low split-S (man=%d alt=%.0f need=%.0f v=%.0f n=%.1f bank=%.0f)\n", int(me->uniqueID.count), p.man, agl(me), need, v, n, bank_deg(me));
				p.lowSplit = true; p.elev = 0.0; p.ail = -0.04 * bank_deg(me); }
			else p.lowSplit = false; }
		else p.lowSplit = false; }
	if (p.man != M_STALL) check_ground(p, me, dt);
	if (!no_stall() && p.elev > 0.0)
	{
		const bool near_ground = p.man == M_PULLUP || p.corrCoeff > 0.3;
		const double crit = aoa_crit_deg(me), aoa = aoa_deg(me), lo = near_ground ? 1.35 * crit : crit, hi = near_ground ? 1.55 * crit : 1.35 * crit;
		if (aoa > lo) { double emax = (hi - aoa) / (hi - lo); if (emax < 0.0) emax = 0.0; if (p.elev > emax) p.elev = emax; } }
	speed_control(p, me);
	{
		static const bool s_cco = env_on("BOB_FAI_CTLCLAMP_OLD");
		if (!s_cco) { auto c11 = [](double& v) { if (v > 1.0) v = 1.0; else if (v < -1.0) v = -1.0; }; c11(p.elev); c11(p.ail); c11(p.rud); } }
	p.aoaRef = aoa_deg(me); p.aoaRefOk = true;
	p.first = false; p.mn_time += dt; }

static int to_stick(double v) { if (v > 1.0) v = 1.0; if (v < -1.0) v = -1.0; return int(v * 32767.0); }

}
void bob_fai_hit(AirStrucPtr trg, ItemPtr shooter)
{	if (trg && shooter && shooter != (ItemPtr)trg && shooter->Status.size == AIRSTRUCSIZE) fai::jk_note_hit(trg, AirStrucPtr(shooter)); }
#include "FIGHTAI_PILOTMA_G.INC"
void bob_fai_reset(AirStrucPtr a)
{	using namespace fai;
	if (!a) return; std::map<int, Pilot>::iterator i = g_p.find(int(a->uniqueID.count)); if (i == g_p.end()) return;
	Pilot& p = i->second; p.stack.clear(); set_man(p, M_NONE); p.tgt = -1; p.airClient = -1; p.defending = false; p.snapT = -1.0; p.intent = 0; }

static double g_rule(fai::Pilot& p, AirStrucPtr me, double eo, double dt)
{	using namespace fai;
	static const bool s_off = getenv("BOB_FAI_GLIM") && !strcmp(getenv("BOB_FAI_GLIM"), "0");
	if (s_off) return eo;
	const Model* m = me->fly.pModel;
	const double mg = m->MaxG <= 0 ? 9.0 : m->MaxG < 30.0 ? m->MaxG : m->MaxG / GRAVITY, ng = m->MinG == 0 ? -4.0 : m->MinG > -30.0 ? m->MinG : m->MinG / GRAVITY;
	const double ext = (p.man == M_PULLUP || p.corrCoeff > 0.3) ? 1.25 : 1.0, n = overload(me);
	extern float bob_wing_limit(AirStrucPtr); extern float bdg_g_limit(AirStrucPtr);
	static const bool s_old = env_on("BOB_FAI_GTOL_OLD");
	double cap = (s_old ? mg : 0.96 * fai_min(double(mg), double(bob_wing_limit(me)))) * ext, capn = (s_old ? ng : 0.96 * ng * fai_min(double(mg), double(bob_wing_limit(me))) / mg) * ext;
	if (!s_old && ext == 1.0) { const double pl = bdg_g_limit(me); if (pl > 1.0 && pl < cap) cap = pl; }
	const double a = aoa_deg(me), q = 100.0 * R2D * double(m->RotVel.x), qp = R2D * G0 * (n - body_of(me).u.z) / fai_max(speed(me), 30.0);
	double np = n; if (a > 1.0 && n > 1.0 && q > qp) np = n * (a + 0.2 * (q - qp)) / a;
	if (np > cap) { if (p.eOut > 0.0) { const double e = p.eOut * cap / np; if (e < p.gLimE) p.gLimE = e; }
		p.gLimE -= 2.0 * (np / cap - 0.95) * dt; if (p.gLimE < -0.5) p.gLimE = -0.5; }
	else if (np < 0.95 * cap) { p.gLimE += 0.25 * dt; if (p.gLimE > 1.0) p.gLimE = 1.0; }
	double nn = n; if (a < -1.0 && n < -1.0 && q < qp) nn = n * (a + 0.2 * (q - qp)) / a;
	if (nn < capn) { if (p.eOut < 0.0) { const double e = p.eOut * capn / nn; if (e > p.gLimLo) p.gLimLo = e; }
		p.gLimLo += 2.0 * (nn / capn - 0.95) * dt; if (p.gLimLo > 0.5) p.gLimLo = 0.5; }
	else if (nn > 0.95 * capn) { p.gLimLo -= 0.25 * dt; if (p.gLimLo < -1.0) p.gLimLo = -1.0; }
	if (eo < p.gLimLo) eo = p.gLimLo;
	return eo > p.gLimE ? p.gLimE : eo;
}

static void faiwho(AirStrucPtr me, int why, int man, int tgt)
{	static const bool s_w = getenv("BOB_TRACE_FAIWHO") != 0; if (!s_w) return;
	static std::map<int, std::pair<int, long> > s_m; std::pair<int, long>& e = s_m[int(me->uniqueID.count)];
	if (e.second == 0 || e.first != why || (e.second % 1500) == 0)
		fprintf(stderr, "[faiwho] id=%d nat=%d type=%d seat=%d why=%d man=%d tgt=%d calls=%ld man_code=%d t=%.1f\n", int(me->uniqueID.count), int(me->nationality), me->classtype ? int(me->classtype->visible) : -1,
		        int(me == Manual_Pilot.ControlledAC2), why, man, tgt, e.second, int(me->ai.manoeuvre), double(mobileitem::timeofday) * 0.01);
	e.first = why; e.second++;
	static long s_tot; if ((++s_tot % 1500) == 1)
		for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile)
		{	AirStrucPtr o = AirStrucPtr(m); std::map<int, fai::Pilot>::iterator i = fai::g_p.find(int(o->uniqueID.count));
			fprintf(stderr, "[faiall] id=%d nat=%d type=%d seat=%d in_fai=%d man_code=%d dead=%d alt=%.0f movecode=%d unf=%d known=%d\n", int(o->uniqueID.count), int(o->nationality), o->classtype ? int(o->classtype->visible) : -1, int(o == Manual_Pilot.ControlledAC2), int(i != fai::g_p.end() && i->second.flewLast), int(o->ai.manoeuvre), int(o->Status.deaded), o->World.Y * 0.01, int(o->movecode), o->ai.unfriendly ? int(o->ai.unfriendly->uniqueID.count) : -1, int(i != fai::g_p.end())); } }
static int fai_tact_class(const fai::Pilot& p, int& code)
{	using namespace fai; const int sm = p.lastSub % 10; code = p.man * 10 + (p.man == M_EATTACK ? sm : 0);
	if (p.defending) return 6;
	if (p.man == M_ATTACK) return 1;
	if (p.man == M_EATTACK) return fai_sub_class(p, sm);
	return 0; }
bool bob_fai_tact_frame(AirStrucPtr me, bool flew)
{	extern void bdg_tact_frame(AirStrucPtr, int, int);
	if (me->movecode != AUTO_COMBAT || fai::is_human(me)) return flew;
	int code = -1, cls = -1;
	if (flew) { std::map<int, fai::Pilot>::iterator i = fai::g_p.find(int(me->uniqueID.count)); if (i != fai::g_p.end()) cls = fai_tact_class(i->second, code); }
	bdg_tact_frame(me, cls, code);
	return flew; }
bool bob_fai_all() { static const int s_on = (getenv("BOB_FAI") && !strcmp(getenv("BOB_FAI"), "0")) ? 0 : 1; return s_on != 0; }
long g_fai_entered=0, g_fai_flown=0;
bool bob_fai_fly(AirStrucPtr me)
{	using namespace fai;
	g_fai_entered++;
	if (!bob_fai_all()) return false;
	if (me == Manual_Pilot.ControlledAC2 && !getenv("BOB_AI_PILOT")) { faiwho(me, 2, -1, -1); return false; }
	if (!me->fly.pAcmModel || !me->fly.pModel || !me->classtype || me->classtype->aerobaticfactor == AEROBATIC_LOW) { if (me->classtype) faiwho(me, 3, -1, -1); return false; }
	if (me->Status.deaded || me->Status.deadtime) { faiwho(me, 4, -1, -1); return false; }
	{	extern bool bdg_gdef_flying(AirStrucPtr);
		if (!cd_flying(me) && bdg_gdef_flying(me)) { faiwho(me, 6, -1, -1); std::map<int, fai::Pilot>::iterator gi = g_p.find(int(me->uniqueID.count)); if (gi != g_p.end()) { if (gi->second.flewLast) gi->second.shand++; gi->second.flewLast = false; gi->second.aoaRefOk = false; gi->second.qLpOk = false; } return false; } }
	if (me == Manual_Pilot.ControlledAC2 && me->fly.pModel->Controlled)
	{	static bool s_said = false; if (!s_said) { s_said = true; fprintf(stderr, "[faiseat] id=%d model Controlled=1 under the AI: cleared (controlmode=%d)\n", int(me->uniqueID.count), int(Manual_Pilot.controlmode)); }
		me->fly.pModel->Controlled = FALSE; }
	Pilot& p = g_p[int(me->uniqueID.count)];
	if (!p.init) init_pilot(p, me);
	static const bool s_ts = getenv("BOB_TRACE_FAISURF") != 0;
	if (s_ts)
	{	const int a = me->fly.pModel->Aileron; p.sf++;
		if (p.flewLast) { if (abs(a - p.lastAil) > 6000) p.sjump++; if (abs(a - p.lastCmd) > 3000) p.sdiff++; }
		p.lastAil = a;
		{ const int dd = a - p.lastAilD; const int dir = dd > 300 ? 1 : dd < -300 ? -1 : 0; if (dir) { if (p.lastDir && dir != p.lastDir) p.sdither++; p.lastDir = dir; } p.lastAilD = a; p.sframes2++; }
		{ const int sg = a > 6553 ? 1 : a < -6553 ? -1 : 0; if (sg && p.lastSign && sg != p.lastSign) p.srev++; if (sg) p.lastSign = sg; }
		if ((p.sf % 3000) == 0) fprintf(stderr, "[faisurf] id=%d frames=%ld jumps>6000=%ld actual-vs-commanded>3000=%ld handed-back=%ld aileron-swings=%ld reversals=%ld\n", int(me->uniqueID.count), p.sf, p.sjump, p.sdiff, p.shand, p.srev, p.sdither); }
	const bool cdf = cd_flying(me);
	if (!cdf && p.man == M_NONE && !by_id(pick_target(p, me))) { faiwho(me, 5, p.man, -1); if (p.flewLast) p.shand++; p.flewLast = false; p.aoaRefOk = false; p.qLpOk = false; return false; }
	faiwho(me, 0, p.man, p.tgt); g_fai_flown++;
	const double dt = Timer_Code.FRAMETIME * 0.01;
	{	static const bool s_am = getenv("BOB_TRACE_AIMMISS") != 0;
		if (s_am) { const V3 P = pos_of(me); if (p.amN > 0 && (p.amN % 400) == 0 && dt > 0.0) { const V3 dv = sub(sub(mul(sub(P, p.amP), 1.0 / dt), vel_of(me)), wind_at(me));
			fprintf(stderr, "[amvel] id=%d nat=%d alt=%.0f dv-wind e/n/u=%.2f/%.2f/%.2f v=%.0f\n", int(me->uniqueID.count), int(me->nationality), me->World.Y * 0.01, dv.x, dv.y, dv.z, speed(me)); }
			p.amP = P; p.amN++; } }
	p.acc += dt; int n = 0;
	{
		static const bool s_wyr = env_on("BOB_FAI_WYRES");
		g_wyResOn = s_wyr && p.qLpOk; if (g_wyResOn) g_wyRes = -(100.0 * R2D * double(me->fly.pModel->RotVel.x) - p.qRef) / R2D; }
	while (p.acc >= TICK && n < 3)
	{	p.acc -= TICK; g_incPitch = 0.0;
		{
			static double s_qs[3] = { -1.0, 0.0, 0.0 }; static bool s_qsr = false;
			if (!s_qsr) { s_qsr = true; const char* v = getenv("BOB_FAI_QSTEP"); if (v) sscanf(v, "%lf,%lf,%lf", &s_qs[0], &s_qs[1], &s_qs[2]); }
			p.qsClock += TICK; p.qsPhase = 0;
			if (s_qs[0] >= 0.0 && p.qsClock >= s_qs[0] && p.qsClock < s_qs[0] + 5.0) p.qsPhase = p.qsClock < s_qs[0] + 2.0 ? 1 : 2;
			if (p.qsPhase) { p.elev = p.qsPhase == 1 ? s_qs[1] : s_qs[2];
			p.ail = -0.04 * bank_deg(me); p.rud = 0.0; p.tick++; } }
		p.fireSet = false; if (!p.qsPhase) { if (cdf) cd_tick(p, me, TICK); else one_tick(p, me, TICK); }
		n++;
		{	static const int s_tp = getenv("BOB_TRACE_FAI_PITCH") ? atoi(getenv("BOB_TRACE_FAI_PITCH")) : -1;
			if (s_tp == int(me->uniqueID.count) || s_tp == 0)
				fprintf(stderr, "[ptrace] id=%d t=%.2f man=%d sub=%d elev=%.2f elevO=%.2f inc=%.2f pitch=%.1f aoa=%.1f n=%.1f bank=%.0f ias=%.0f alt=%.0f tgt=%d q=%.2f qs=%d tas=%.0f qd=%.3f es=%.3f\n", int(me->uniqueID.count),
				        double(mobileitem::timeofday) * 0.01, p.man, p.man == M_EATTACK ? p.lastSub : -1, p.elev, p.elevO, g_incPitch, pitch_deg(me), aoa_deg(me), overload(me), bank_deg(me), ias(me), agl(me), p.tgt, 100.0 * R2D * double(me->fly.pModel->RotVel.x), p.qsPhase, speed(me), p.qDamp, p.eOut); } }
	if (p.acc > TICK) p.acc = 0.0;
	g_wyResOn = false;
	{
		static const bool s_qdo = env_on("BOB_FAI_QDAMP_OLD");
		static const double s_qk = getenv("BOB_FAI_QDAMP_K") ? atof(getenv("BOB_FAI_QDAMP_K")) : 1.4, s_qtw = getenv("BOB_FAI_QDAMP_TW") ? atof(getenv("BOB_FAI_QDAMP_TW")) : 1.0;
		const double q = 100.0 * R2D * double(me->fly.pModel->RotVel.x);
		if (!p.qLpOk) { p.qLp = q; p.qLpOk = true; }
		p.qLp += (q - p.qLp) * (dt / (s_qtw + dt));
		static const bool s_qfp = !(getenv("BOB_FAI_QDAMP_REF") && !strcmp(getenv("BOB_FAI_QDAMP_REF"), "0"));
		const double qref = p.qRef = s_qfp ? R2D * G0 * (overload(me) - body_of(me).u.z) / fai_max(speed(me), 30.0) : p.qLp;
		static const bool s_qsd = env_on("BOB_FAI_QSTEP_DAMP");
		p.qDamp = (s_qdo || (p.qsPhase && !s_qsd)) ? 0.0 : s_qk * (q - qref) / fai_max(ias(me), 40.0);
		static const bool s_qg = env_on("BOB_FAI_QDAMP_GATE");
		if (s_qg && p.qDamp != 0.0)
		{	const double thr = (p.tick - p.limTick <= 2) ? p.limAoa - 1.5 : ref_critx() * aoa_crit_deg(me) - 2.0;
			double g = (aoa_deg(me) - (thr - 2.0)) / 2.0; if (g < 0.0) g = 0.0; if (g > 1.0) g = 1.0; p.qDamp *= g; } }
	p.eCapHi = 1.0; p.eCapLo = -1.0;
	ACMMODEL& ACM = *me->fly.pAcmModel;
	{	auto slew = [](double& o, double c, double rate, double dt) { if (c > 1.0) c = 1.0; if (c < -1.0) c = -1.0; const double s = rate * dt; o = c > o + s ? o + s : c < o - s ? o - s : c; };
		static const bool s_oldctl = getenv("BOB_FAI_CTL_REF") && !strcmp(getenv("BOB_FAI_CTL_REF"), "0");
		if (no_rates()) { p.elevO = p.elev; p.ailO = p.ail; p.rudO = p.rud; }
		else if (!s_oldctl)
		{
			auto flt = [](double tgt, double cur, double tau, double creep, double dt) { double v = tgt + (cur - tgt) * exp(-dt / tau);
				if (v < tgt) { v += creep * dt; if (v > tgt) v = tgt; } else if (v > tgt) { v -= creep * dt; if (v < tgt) v = tgt; } return v; };
			auto c11 = [](double v) { return v > 1.0 ? 1.0 : v < -1.0 ? -1.0 : v; };
			static const bool s_noauth = getenv("BOB_FAI_CTL_NOAUTH") && strcmp(getenv("BOB_FAI_CTL_NOAUTH"), "0");
			double ka = 1.0, kr = 1.0, ke = 1.0;
			const int vis = int(me->classtype->visible); const bool f86 = vis == int(F86), mig = vis == int(MIG15) || vis == int(CMIG15);
			static const bool s_migpe = env_on("BOB_FAI_MIG_PELEV");
			const bool pAil = f86 || mig, pElev = f86 || (mig && s_migpe);
			if (!s_noauth) { const double v = (speed(me) + 50.0) * 0.5, v2 = v * v, ath = 100.0, rth = 100.0, eth = 112.0;
				if (v > ath && !pAil) ka = fai_max(0.2, ath * ath * ath / (v2 * v)); if (v2 > rth * rth) kr = fai_max(0.2, rth * rth / v2); if (v2 > eth * eth && !pElev) ke = fai_max(0.4, eth * eth / v2); }
			auto clA = [](double v, double k) { return v < -k ? -k : v > k ? k : v; };
			const double ca = clA(c11(p.ail), ka), ce = clA(c11(p.elev), ke), cr = clA(c11(p.rud), kr);
			p.ailO = flt(ca, p.ailO, 0.2 * (1.0 + 0.3 * fabs(c11(p.ail))), 0.025, dt);
			p.elevF = flt(ce, p.elevF, 0.3 * (1.0 + 0.3 * fabs(c11(p.elev))), 0.022, dt);
			p.elevO = c11(p.elevF - (s_noauth ? 0.0 : 0.25 * (1.0 - ke)));
			p.eCapHi = c11(ke - (s_noauth ? 0.0 : 0.25 * (1.0 - ke))); p.eCapLo = c11(-ke - (s_noauth ? 0.0 : 0.25 * (1.0 - ke)));
			p.rudO = flt(cr, p.rudO, 0.35 * (1.0 + 0.3 * fabs(c11(p.rud))), 0.025, dt);
		}
		else
		{	static const double s_tau = getenv("BOB_FAI_SMOOTH") ? atof(getenv("BOB_FAI_SMOOTH")) : 0.1;
			double ce = p.elev, ca = p.ail, cr = p.rud;
			const bool urgent = p.man == M_PULLUP || p.corrCoeff > 0.3;
			if (urgent) { p.elevF = ce; p.ailF = ca; p.rudF = cr; slew(p.elevO, ce, 6.0, dt); slew(p.ailO, ca, 8.0, dt); slew(p.rudO, cr, 6.0, dt); }
			else { static const bool s_ef = getenv("BOB_FAI_SMOOTH_ELEV") && strcmp(getenv("BOB_FAI_SMOOTH_ELEV"), "0");
				static const double s_er = getenv("BOB_FAI_ELEVRATE") ? atof(getenv("BOB_FAI_ELEVRATE")) : 20.0;
				if (s_tau > 0.0) { const double k = dt / (s_tau + dt); p.elevF += k * (ce - p.elevF); p.ailF += k * (ca - p.ailF); p.rudF += k * (cr - p.rudF); ce = p.elevF; ca = p.ailF; cr = p.rudF; }
			if (!s_ef) { ce = p.elev; p.elevF = ce; }
			static const double s_ar = getenv("BOB_FAI_AILRATE") ? atof(getenv("BOB_FAI_AILRATE")) : 4.0;
			slew(p.elevO, ce, s_er, dt); slew(p.ailO, ca, s_ar, dt); slew(p.rudO, cr, 3.0, dt); } } }
	{	double eo = p.elevO - p.qDamp;
		const double hi = fai_max(p.elevO, p.eCapHi), lo = fai_min(p.elevO, p.eCapLo); if (eo > hi) eo = hi; if (eo < lo) eo = lo;
		eo = g_rule(p, me, eo, dt);
		p.eOut = eo; ACM.SetElevator(-to_stick(eo)); }
	{	static const bool s_eo = env_on("BOB_FAI_EMERG_OLD"); static std::map<int, int> s_saved;
		const bool em = !s_eo && (p.man == M_PULLUP || p.man == M_TERRAIN || p.corrCoeff > 0.3); const int id = int(me->uniqueID.count);
		if (em) { if (!s_saved.count(id) && me->ai.manoeuvre != MANOEUVRE_LOWALT) s_saved[id] = int(me->ai.manoeuvre); me->ai.manoeuvre = MANOEUVRE_LOWALT; }
		else if (s_saved.count(id)) { me->ai.manoeuvre = MANOEUVRE(s_saved[id]); s_saved.erase(id); } }
	ACM.SetAileron(to_stick(p.ailO)); p.lastCmd = to_stick(p.ailO); p.flewLast = true;
	static const bool s_norud = !(getenv("BOB_FAI_RUDDER") && strcmp(getenv("BOB_FAI_RUDDER"), "0"));
	ACM.SetRudder(s_norud && p.man != M_STALL ? 0 : to_stick(p.rudO));
	ACM.Thrust(SWord(p.power > 1.0 ? 100 : int(p.power * 100.0 + 0.5)));
	if ((ref_mode() && p.flaps >= 0.5) || (!ref_mode() && p.brake)) ACM.SpeedBrakesOut(); else ACM.SpeedBrakesIn();
	{ static const bool s_latch = getenv("BOB_FAI_LATCH_OLD") && strcmp(getenv("BOB_FAI_LATCH_OLD"), "0"); if (!s_latch && !p.fireSet && p.fire) { p.fire = false;  } }
	{ if (p.fire && ma_pilot_cant_aim(me)) { p.fire = false; g_fg[g_fgh][7]++; } }
	{
		static const bool s_ga = getenv("BOB_TRACE_GUNAIM") != 0; AirStrucPtr gt = s_ga ? by_id(p.tgt) : 0;
		if (gt && gt->classtype && gt->classtype->aerobaticfactor == AEROBATIC_LOW && me->nationality != gt->nationality)
		{	const V3 gl = sub(pos_of(gt), pos_of(me)); const double gd = len(gl);
			if (gd < 700.0) fprintf(stderr, "[gunai-f] t=%.2f id=%d tgt=%d man=%d d=%.0f off=%.1f ty=%.1f tz=%.1f fire=%d bd=%d sd=%d v=%.0f n=%.1f\n", me->timeofday * 0.01, int(me->uniqueID.count), p.tgt, int(p.man), gd,
			        acos(fai_max(-1.0, fai_min(1.0, dot(body_of(me).f, unit(gl))))) * R2D, p.aimTy, p.aimTz, int(p.fire), p.bulletDelay, int(me->weap.ShootDelay), speed(me), overload(me)); } }
	if (p.fire) { AirStrucPtr t = by_id(p.tgt); if (t) me->ai.unfriendly = t; g_fg[g_fgh][5]++; if (me->weap.ShootDelay <= 0) g_fg[g_fgh][6]++; me->PublicFireABullet(10); }
	{
		static const bool s_on = getenv("BOB_TRACE_FGUN") != 0;
		if (s_on && p.fgStart > -100000 && p.tick - p.fgStart > 0 && p.tick - p.fgStart <= 40)
		{	AirStrucPtr t = by_id(p.fgTgt);
			if (t)
			{	const Body b = body_of(me); V3 Ve = sub(pos_of(t), pos_of(me)); const double d = len(Ve);
				const V3 rv = sub(vel_of(t), vel_of(me)); const double T = d * p.bullTime;
				const V3 Tb = to_body(b, add(Ve, mul(rv, T)));
				double miss;
				{	const double T2 = d / (1.0 / p.bullTime + speed(me));
					V3 a = add(Ve, mul(vel_of(t), T2)); a.z += 0.5 * 9.81 * T2 * T2; const V3 ab = to_body(b, a);
					miss = ab.x > 0.0 ? sqrt(ab.y * ab.y + ab.z * ab.z) : 999.0; }
				const V3 bias = to_body(b, mul(sub(mul(b.f, speed(me)), vel_of(me)), T));
				p.fgN++; p.fgMiss += miss < 100.0 ? miss : 100.0; if (miss < 4.0) p.fgIn4++; if (miss < 8.0) p.fgIn8++; p.fgBy += bias.y; p.fgBz += bias.z;
				if (p.tick - p.fgStart == 40)
					fprintf(stderr, "[fgt] id=%d nat=%d fn=%d in4=%d in8=%d miss=%.1f by=%.2f bz=%.2f man=%d sub=%d d=%.0f\n", int(me->uniqueID.count), int(me->nationality), p.fgFn,
					        p.fgIn4, p.fgIn8, p.fgMiss / p.fgN, p.fgBy / p.fgN, p.fgBz / p.fgN, p.man, p.lastSub, d); } } }
	if (tr() && n && (p.tick % 33) == 0)
	{	AirStrucPtr t = by_id(p.tgt); double r = t ? len(sub(pos_of(t), pos_of(me))) : -1.0;
		fprintf(stderr, "[fai] id=%d nat=%d man=%d tgt=%d r=%.0f v=%.0f alt=%.0f n=%.1f aoa=%.1f bank=%.0f elev=%.2f ail=%.2f thr=%.2f fire=%d bd=%d p=%.0f wing=%.1f sub=%d ias=%.0f wd=%.0f simple=%d ctl=%d\n",
		        int(me->uniqueID.count), int(me->nationality), p.man, p.tgt, r, speed(me), me->World.Y * 0.01, overload(me), aoa_deg(me), bank_deg(me), p.elev, p.ail, p.power, int(p.fire), p.bulletDelay,
		        double(me->fly.pModel->RotVel.z) * 100.0 * R2D, aoa_wing_deg(me), p.man == M_EATTACK ? p.lastSub : -1, ias(me), pair_leader(me) ? len(sub(pos_of(pair_leader(me)), pos_of(me))) : -1.0, int(me->ai.simpleacm), int(me->fly.pModel->Controlled)); }
	if (p.fire) p.blFired = true;
return true; }


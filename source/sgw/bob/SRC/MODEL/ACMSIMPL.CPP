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
#define F_COMMON
#define F_BATTLE



#include "COLLIDED.H"
#include "DOSDEFS.H"
#include <unistd.h>
#include "RADDEF.H"
#include "WORLDINC.H"


#include "MODVEC.H"
#include "MODEL.H"
#include "AIRSTRUC.H"
#include "ACMMODEL.H"



#include "FLYMODEL.H"
#include "MYMATH.H"
#include "ENUMBITS.M"
#include "MYTIME.H"
#include "RANGES.H"
#include "MISSMAN2.H"
#include "MOVEMENT.H"
#include "TRANSITE.H"
#include "SHAPES.H"


#include "AI.H"
#include "MILES.H"
#include "LANDSCAP.H"
#include "VIEWSEL.H"
#include "3DCOM.H"
#include "SPEED.H"
#include "RCHATTER.H"
#include "PERSONS2.H"

#include "MODEL.H"




SLong	const	MAXAUTOTHRUST = 100;	
RequiredBankDataElement 	CombatReqBankData[] =
			{
				{ANGLES_FifthDeg, ANGLES_10Deg},
				{ANGLES_2Deg, ANGLES_20Deg},
				{ANGLES_10Deg, ANGLES_45Deg},
				{ANGLES_45Deg, MAXCOMBATROLL},
				{ANGLES_180BareDeg, MAXCOMBATROLL}
			};
enum ACM_COMMAND : int;

extern RequiredBankDataElement GentleBankData[];

#if defined(BOB_LINUX)
static double g_fmBenchN = 0;
static int g_scClamp = 0;
#endif
Float	ACMAirStruc::CalcSimpleAccel ()
{
	if((classtype->aerobaticfactor == AEROBATIC_LOW) || (fly.numinsag))
	{
		INT3;
		return(0);
	}

	MODEL& MOD = *fly.pModel;
	ACMMODEL& ACM = *fly.pAcmModel;
	Float Thrust, Drag, Lift;
	Float mass;
	Float accel;
	Float fvel = vel_ * 0.0001;
	Float sinroll, cosroll;
	Float N;

	mass = classtype->weightempty * 0.01;
	for(SWord i = 0; i < 4; i++)	mass += fly.fuel_content[i] * 0.00001;

	PMAINPLANE pMainPlane = MOD.MainPlaneList;

	FP qS = 0.5 * MOD.AmbDensity *  fvel * fvel * pMainPlane->Area;

	Lift = Model_InstTurnRate(this) * fvel * 100;
	if(Lift < 0)	Lift *= -1;
	MODMAXMIN(Lift, 9.8, (9.0 * 9.8));
	Lift *= mass;
	
#if defined(BOB_LINUX)
	if (g_fmBenchN > 0) Lift = g_fmBenchN * 9.80665 * mass;
#endif
	if(Lift > 1.0 * qS) Lift = 1.0 * qS;

#if defined(BOB_LINUX)
	FP cdoScale = 1.0;
	{ static int oldm = -1; static double cs[3] = {0.66, 0.90, 0.87}; if (oldm < 0) { oldm = getenv("BOB_FM_OLD") ? 1 : 0; if (getenv("BOB_FM_CDOS")) sscanf(getenv("BOB_FM_CDOS"), "%lf,%lf,%lf", &cs[0], &cs[1], &cs[2]); }
	  if (!oldm) { const int vis = int(classtype->visible); cdoScale = FP(vis == SPIT ? cs[0] : vis == HURR ? cs[1] : vis == ME109 ? cs[2] : 1.0); } }
	Drag = pMainPlane->Cdo * cdoScale * qS + pMainPlane->k * Lift * Lift / qS;
#else
	Drag = pMainPlane->Cdo * qS + pMainPlane->k * Lift * Lift / qS;
#endif

	PENGINE pEngine = MOD.EngineList;

	UByte	FF = FlyingFactor();
	AircraftAnimData*	adptr = (AircraftAnimData *)Anim;

	Float ThrustPercent = -25.0 + 1.25 * fly.thrustpercent;
	FP etaProp = 1.05;
	FP supercharger = 2.0 * (classtype->abs_ceiling - World.Y) / classtype->abs_ceiling;
#if defined(BOB_LINUX)
	{ static int sc = -1; if (sc < 0) sc = getenv("BOB_NO_SC_CLAMP") ? 0 : 1; if ((sc || g_scClamp) && supercharger > 1) supercharger = 1; }
	{ static int oldm = -1; if (oldm < 0) oldm = getenv("BOB_FM_OLD") ? 1 : 0;
	  static double tune[4] = {-1, 0, 0, 0};
	  if (tune[0] < 0) { tune[0] = getenv("BOB_FM_ETA") ? atof(getenv("BOB_FM_ETA")) : 0.95; tune[1] = getenv("BOB_FM_V0") ? atof(getenv("BOB_FM_V0")) : 50.0; tune[2] = getenv("BOB_FM_RISE") ? atof(getenv("BOB_FM_RISE")) : 0.12; tune[3] = getenv("BOB_FM_HR") ? atof(getenv("BOB_FM_HR")) : 0; }
	  if (!oldm)
	  {	const int vis = int(classtype->visible);
		const double hm = double(World.Y) * 0.01;
		double hr = (vis == SPIT || vis == HURR) ? 4950.0 : (vis == ME109 || vis == ME110) ? 4500.0 : 0.5 * double(classtype->abs_ceiling) * 0.01;
		if (tune[3] > 0) hr = tune[3];
		const double sg = pow(1.0 - 2.3064e-5 * (hm > 0 ? hm : 0), 4.2559), sgr = pow(1.0 - 2.3064e-5 * hr, 4.2559);
		const double rise = tune[2];
		double f = (hm < hr) ? (1.0 - rise) + rise * (hm > 0 ? hm : 0) / hr : ((1.0 + rise) * sg / sgr - rise);
		if (f < 0) f = 0;
		supercharger = FP(f);
		{ static double kap = -1; if (kap < 0) kap = getenv("BOB_FM_KAP") ? atof(getenv("BOB_FM_KAP")) : 0.03; double ka = 1.0 - kap * 0.001 * (hm > 0 ? hm : 0); if (ka < 0.5) ka = 0.5;
		  etaProp = FP(tune[0] * ka * (1.0 - exp(-double(fvel) / tune[1]))); }
		{ static double pw[3] = {1.0, 1.15, 1.12}; static int pi = 0; if (!pi) { pi = 1; if (getenv("BOB_FM_PWR")) sscanf(getenv("BOB_FM_PWR"), "%lf,%lf,%lf", &pw[0], &pw[1], &pw[2]); }
		  supercharger *= FP(vis == SPIT ? pw[0] : vis == HURR ? pw[1] : vis == ME109 ? pw[2] : 1.0); }
	  } }
#endif

	if(pEngine)
	{
		FP Power = (255.0 - FP(adptr->ENGINELEFT)) / 255.0 * pEngine->p0;
		if(pEngine->List.NextItem())	Power += (255.0 - FP(adptr->ENGINERIGHT)) / 255.0 * pEngine->List.NextItem()->p0;
		Thrust = Power * ThrustPercent * supercharger / vel_ * (etaProp * 0.01 * 10000.0);
	}
	else
		Thrust = 7457000000 / vel_;

	Drag *= (1024 + adptr->LEFTWINGOUT + adptr->LEFTWINGIN + adptr->RIGHTWINGIN + adptr->RIGHTWINGOUT);
	Drag /= 1024;

#if defined(BOB_LINUX)
	if (g_fmBenchN > 0 && getenv("BOB_FM_BENCH_DBG") && fvel > 170 && fvel < 171) fprintf(stderr, "[fmdbg] v=%.1f thrust=%.0f drag=%.0f mass=%.0f qS=%.0f lift=%.0f ThrustPercent=%.1f sc=%.2f\n", double(fvel), double(Thrust), double(Drag), double(mass), double(qS), double(Lift), double(ThrustPercent), double(supercharger));
#endif
	accel = (Thrust - Drag)/mass;
	if(fvel != 0)
		accel -= 9.8065 * 0.0001 * vel_y/fvel ; 

	return(accel);

}


#if defined(BOB_LINUX)
static double fmb_sigma(double alt) { return pow(1.0 - 2.3064e-5 * alt, 4.2559); }
double fmb_accel(ACMAirStruc* a, double alt, double v, double vy, double n, double thr)
{	const SLong w = a->World.Y; const SLong vl = a->vel_; const SLong vyl = a->vel_y; const SWord tp = a->fly.thrustpercent;
	const FP dens = a->fly.pModel->AmbDensity;
	a->World.Y = SLong(alt * 100.0); a->vel_ = SLong(v * 1e4); a->vel_y = SLong(vy * 1e4); a->fly.thrustpercent = SWord(thr);
	a->fly.pModel->AmbDensity = FP(0.0001225 * fmb_sigma(alt));
	g_fmBenchN = n;
	AircraftAnimData* ad = (AircraftAnimData*)a->Anim; const UByte sv[6] = {ad->ENGINELEFT, ad->ENGINERIGHT, ad->LEFTWINGOUT, ad->LEFTWINGIN, ad->RIGHTWINGIN, ad->RIGHTWINGOUT};
	ad->ENGINELEFT = ad->ENGINERIGHT = ad->LEFTWINGOUT = ad->LEFTWINGIN = ad->RIGHTWINGIN = ad->RIGHTWINGOUT = 0;
	const double r = a->CalcSimpleAccel();
	ad->ENGINELEFT = sv[0]; ad->ENGINERIGHT = sv[1]; ad->LEFTWINGOUT = sv[2]; ad->LEFTWINGIN = sv[3]; ad->RIGHTWINGIN = sv[4]; ad->RIGHTWINGOUT = sv[5];
	g_fmBenchN = 0;
	a->World.Y = w; a->vel_ = vl; a->vel_y = vyl; a->fly.thrustpercent = tp; a->fly.pModel->AmbDensity = dens;
	return r;
}
static double fmb_vmax(ACMAirStruc* a, double alt, double thr)
{	double lo = 40, hi = 600;
	for (int i = 0; i < 50; i++) { const double m = 0.5 * (lo + hi); if (fmb_accel(a, alt, m, 0, 1, thr) > 0) lo = m; else hi = m; }
	return lo; }
static void fmb_climb(ACMAirStruc* a, double alt, double thr, double& roc, double& vbest)
{	roc = -1e9; vbest = 0;
	for (double v = a->classtype->minvel * 1e-4 * 1.2; v < 260; v += 1) { const double r = fmb_accel(a, alt, v, 0, 1, thr) * v / 9.80665; if (r > roc) { roc = r; vbest = v; } } }
static void fmb_turn(ACMAirStruc* a, double alt, double thr, double& rate, double& vbest, double& nbest)
{	rate = 0; vbest = 0; nbest = 0;
	for (double v = a->classtype->minvel * 1e-4 * 1.2; v < 300; v += 1)
	{	double lo = 1, hi = 7;
		const double rho = 0.0001225 * fmb_sigma(alt);
		double mass = a->classtype->weightempty * 0.01; for (int i = 0; i < 4; i++) mass += a->fly.fuel_content[i] * 0.00001;
		const double nlift = 0.5 * double(rho) * v * v * double(a->fly.pModel->MainPlaneList->Area) / (mass * 9.80665);
		if (nlift < hi) hi = nlift;
		if (hi <= 1.0 || fmb_accel(a, alt, v, 0, 1, thr) < 0) continue;
		for (int i = 0; i < 30; i++) { const double m = 0.5 * (lo + hi); if (fmb_accel(a, alt, v, 0, m, thr) > 0) lo = m; else hi = m; }
		const double r = 9.80665 * sqrt(lo * lo - 1.0) / v * 57.2958;
		if (r > rate) { rate = r; vbest = v; nbest = lo; } } }
static FP fmb_skyrho() { FP d, t, p; MissManCampSky().Ambient(0, d, t, p); return d; }
void bob_fm_bench(ACMAirStruc* a)
{	static int calls = 0, lastNew = 0; static unsigned done = 0;
	const int vis = int(a->classtype->visible);
	calls++;
	if (!(done & (1u << (vis & 31))))
	{	done |= 1u << (vis & 31); lastNew = calls;
		const char* base = (vis == ME109) ? "Bf109E" : (vis == HURR) ? "Hurricane" : (vis == SPIT) ? "Spitfire" : (vis == ME110) ? "Bf110" : (vis == JU87) ? "Ju87" : "other";
		MODEL& M = *a->fly.pModel; double mass = a->classtype->weightempty * 0.01; for (int i = 0; i < 4; i++) mass += a->fly.fuel_content[i] * 0.00001;
		fprintf(stderr, "[fmbench] mission sky SL density %.6f (ISA 0.0001225)\n[fmbench] %s vis=%d mass=%.0fkg area=%.2f Cdo=%.4f k=%.4f p0=%.0f absceil=%d maxvel=%.1f minvel=%.1f anim(el,er,wing)=%d,%d,%d nextEng=%d\n", double(fmb_skyrho()), base, vis, mass,
			double(M.MainPlaneList->Area), double(M.MainPlaneList->Cdo), double(M.MainPlaneList->k), M.EngineList ? double(M.EngineList->p0) : 0.0,
			int(a->classtype->abs_ceiling), a->classtype->maxvel * 1e-4, a->classtype->minvel * 1e-4, int(((AircraftAnimData*)a->Anim)->ENGINELEFT), int(((AircraftAnimData*)a->Anim)->ENGINERIGHT), int(((AircraftAnimData*)a->Anim)->LEFTWINGOUT), M.EngineList && M.EngineList->List.NextItem() ? 1 : 0);
		for (int pass = 0; pass < 2; pass++)
		{ g_scClamp = pass; char nmb[48]; snprintf(nmb, sizeof nmb, "%s%s", base, pass ? "+SCclamp" : ""); const char* nm = nmb;
		const double alts[] = {0, 3048, 3000, 5000, 6000, 7000};
		for (int k = 0; k < 6; k++) { const double h = alts[k]; if (k == 1) continue;
			const double v = fmb_vmax(a, h, 100), v2 = fmb_vmax(a, h, 200); double roc, vb; fmb_climb(a, h, 100, roc, vb);
			fprintf(stderr, "[fmbench] %s alt=%.0fm Vmax(thr100)=%.1f m/s TAS=%.0f km/h IAS=%.0f km/h  thr200=%.1f m/s | climb %.1f m/s at %.0f m/s TAS (IAS %.0f)\n", nm, h, v, v * 3.6,
				v * sqrt(fmb_sigma(h)) * 3.6, v2, roc, vb, vb * sqrt(fmb_sigma(h)) * 3.6); }
		{
			double t = 0; for (double h = 0; h < 5000; h += 100) { double roc, vb; fmb_climb(a, h + 50, 100, roc, vb); t += 100.0 / (roc > 0.1 ? roc : 0.1); }
			double t4 = 0; for (double h = 0; h < 4000; h += 100) { double roc, vb; fmb_climb(a, h + 50, 100, roc, vb); t4 += 100.0 / (roc > 0.1 ? roc : 0.1); }
			double t15 = 0; for (double h = 0; h < 4572; h += 100) { double roc, vb; fmb_climb(a, h + 50, 100, roc, vb); t15 += 100.0 / (roc > 0.1 ? roc : 0.1); }
			fprintf(stderr, "[fmbench] %s time to 4000 m = %.0f s, to 15000 ft = %.0f s\n", nm, t4, t15);
			double t20 = 0; for (double h = 0; h < 6096; h += 100) { double roc, vb; fmb_climb(a, h + 50, 100, roc, vb); t20 += 100.0 / (roc > 0.1 ? roc : 0.1); }
			fprintf(stderr, "[fmbench] %s time to 5000 m = %.0f s, to 20000 ft = %.0f s (thr100, best-climb speed at each height)\n", nm, t, t20); }
		for (int k = 0; k < 2; k++) { const double h = k ? 3000 : 0; double rate, vb, nb; fmb_turn(a, h, 100, rate, vb, nb);
			fprintf(stderr, "[fmbench] %s sustained turn alt=%.0fm: %.1f deg/s (360 in %.1f s) at %.0f m/s TAS, %.2f g, radius %.0f m\n", nm, h, rate, 360.0 / rate, vb, nb, vb / (rate / 57.2958)); }
		{
			for (int ang = 30; ang <= 45; ang += 15)
			{	double v = 0.9 * fmb_vmax(a, 3000, 100), alt = 3000, t = 0; const double ga = ang * 0.0174533; const double v0 = v;
				char buf[200]; int nb = 0;
				for (int s = 1; s <= 200; s++)
				{	const double acc = fmb_accel(a, alt, v, -v * sin(ga), cos(ga), 100); v += acc * 0.1; alt -= v * sin(ga) * 0.1; t += 0.1;
					if (s % 50 == 0) nb += snprintf(buf + nb, sizeof buf - nb, " t=%ds v=%.0f(IAS %.0f) alt=%.0f;", s / 10, v, v * sqrt(fmb_sigma(alt)), alt); }
				fprintf(stderr, "[fmbench] %s dive %d deg from %.0f m/s at 3000 m, thr100:%s\n", nm, ang, v0, buf); } }
		for (int k = 0; k < 3; k++) { static const double ias_mph[] = {200, 300, 400}; const double ias = ias_mph[k] * 0.44704;
			const double h = 3000; const double v = ias / sqrt(fmb_sigma(h));
			const SLong vl = a->vel_, w = a->World.Y; const FP dens = M.AmbDensity;
			a->vel_ = SLong(v * 1e4); a->World.Y = SLong(h * 100); M.AmbDensity = FP(0.0001225 * fmb_sigma(h));
			const double pr = a->CalcMaxPitchRate() / 182.04;
			a->vel_ = vl; a->World.Y = w; M.AmbDensity = dens;
			fprintf(stderr, "[fmbench] %s max pitch rate (AI cap, 3000 m, IAS %.0f mph): %.1f deg/s\n", nm, ias_mph[k], pr); }
		g_scClamp = 0; }
		fflush(stderr);
	}
	if (calls - lastNew > 3000) { fprintf(stderr, "[fmbench] done\n"); fflush(stderr); fflush(stdout); _exit(0); }
}
static AirStrucPtr g_fb_ac[4], g_fb_unf[4]; static int g_fb_n = 0;
bool bob_fm_fbench_immune(void* it) { for (int i = 0; i < g_fb_n; i++) if (it == (void*)g_fb_ac[i]) return true; return false; }
void bob_fm_fbench_hold(MobileItemPtr list)
{	if (!g_fb_n) return;
	for (AirStrucPtr ac = AirStrucPtr(list); ac; ac = AirStrucPtr(ac->nextmobile))
		for (int i = 0; i < g_fb_n; i++) if (ac == g_fb_ac[i])
	{	if (g_fb_unf[i] && g_fb_unf[i]->Status.size == AIRSTRUCSIZE && !g_fb_unf[i]->Status.deaded && ac->ai.unfriendly != g_fb_unf[i]) ac->SetUnfriendly(g_fb_unf[i]);
		if (ac->movecode != AUTO_COMBAT) { static int said = 0; if (said++ < 60) fprintf(stderr, "[ffb-hold] uid=%d movecode=%d man=%d simple=%d info=%d unf=%p saved=%p alt=%.0f v=%.0f\n", int(ac->uniqueID.count), int(ac->movecode), int(ac->ai.manoeuvre), int(ac->ai.simpleacm), int(ac->information), (void*)ac->ai.unfriendly, (void*)g_fb_unf[i], ac->World.Y*0.01, ac->vel_*1e-4); }
		if (ac->movecode != AUTO_COMBAT && ac->ai.unfriendly) { ac->movecode = AUTO_COMBAT; ac->ai.manoeuvre = MANOEUVRE_SELECT; ac->ai.simpleacm = FALSE; } }
}
void bob_fm_fbench(ACMAirStruc* a)
{	struct St { int uid; int stage; double t, tclimb, integ, lastv; double hist[400]; int hn; double nextprint; double stable; bool done; double lias, dias, pcmd, ias0; };
	static St st[4]; static int nst = 0; static int on = -1; static const char* only = 0; static double cias = 270;
	if (on < 0) { on = getenv("BOB_FM_FBENCH") ? 1 : 0; only = getenv("BOB_FM_FBENCH_ONLY"); if (getenv("BOB_FM_FBENCH_IAS")) cias = atof(getenv("BOB_FM_FBENCH_IAS")); }
	if (!on || !a->fly.pModel || !a->fly.pAcmModel) return;
	const int vis = int(a->classtype->visible);
	const char* nm = (vis == ME109) ? "Bf109E" : (vis == HURR) ? "Hurricane" : (vis == SPIT) ? "Spitfire" : 0; if (!nm) return;
	if (only && !(vis == ME109 ? !strcmp(only, "109") : vis == HURR ? !strcmp(only, "hurr") : !strcmp(only, "spit"))) return;
	St* s = 0;
	for (int i = 0; i < nst; i++) if (st[i].uid == int(a->uniqueID.count)) s = &st[i];
	if (!s) { if (nst >= 4) return;
		s = &st[nst++]; g_fb_ac[g_fb_n] = AirStrucPtr(a); g_fb_unf[g_fb_n] = 0; g_fb_n = nst; memset(s, 0, sizeof *s); s->uid = int(a->uniqueID.count); s->stage = 0; s->nextprint = 500;
		MODEL& M0 = *a->fly.pModel; double mass = a->classtype->weightempty * 0.01; for (int i = 0; i < 4; i++) mass += a->fly.fuel_content[i] * 0.00001;
		fprintf(stderr, "[ffb] %s uid=%d start alt=%.0f m TAS=%.0f m/s mass=%.0f kg rho=%.6f p0=%.0f Cdo=%.4f\n", nm, s->uid, M0.Pos.y * 0.01, a->vel_ * 1e-4, mass, double(M0.AmbDensity), M0.EngineList ? double(M0.EngineList->p0) : 0.0, double(M0.MainPlaneList->Cdo)); }
	MODEL& M = *a->fly.pModel;
	ACMMODEL& ACM = *a->fly.pAcmModel;
	for (int i = 0; i < g_fb_n; i++) if (g_fb_ac[i] == AirStrucPtr(a) && a->ai.unfriendly) g_fb_unf[i] = AirStrucPtr(a->ai.unfriendly);
	if (s->done) { ACM.Clear(); ACM.Thrust(100); ACM.VelPitch(0); ACM.Roll(0); return; }
	const double dt = Timer_Code.FRAMETIME * 0.01; s->t += dt;
	const double alt = M.Pos.y * 0.01, tas = a->vel_ * 1e-4, ias = tas * sqrt(double(M.AmbDensity) / 0.0001225) * 3.6;
	if (s->hn < 400) s->hist[s->hn++] = alt; else { memmove(s->hist, s->hist + 1, 399 * sizeof(double)); s->hist[399] = alt; }
	const int w = int(10.0 / dt) < s->hn - 1 ? int(10.0 / dt) : s->hn - 1;
	const double roc = (s->hn > 1 && w > 0) ? (alt - s->hist[s->hn - 1 - w]) / (w * dt) : 0;
	double path = 0; const double lvl[3] = {400, 5000, 6000};
	switch (s->stage)
	{	case 0: path = -25; if (alt < 450) { s->stage = 1; s->t = 0; s->stable = 0; s->lastv = tas; fprintf(stderr, "[ffb] %s dive done, TAS %.0f m/s dt=%.3f\n", nm, tas, dt); } break;
		case 1: case 3: case 5:
		{	static const int skiplv = getenv("BOB_FM_FBENCH_SKIPLVL") ? 1 : 0;
			if (skiplv && s->stage != 5) { s->stage++; s->integ = 8; s->t = 0; s->stable = 0; break; }
			const double tg = lvl[s->stage / 2]; path = 0.015 * (tg - alt) - 0.15 * roc; if (path > 5) path = 5; if (path < -5) path = -5;
			if (fmod(s->t, 10.0) < dt) { const double acc = (tas - s->lastv) / 10.0; s->lastv = tas;
				fprintf(stderr, "[ffb] %s level %.0f m t=%.0f alt=%.0f TAS=%.1f m/s (%.0f km/h) IAS=%.0f acc=%.3f m/s2 rho=%.6f\n", nm, tg, s->t, alt, tas, tas * 3.6, ias, acc, double(M.AmbDensity));
				if (s->t > 30 && alt > tg - 40 && alt < tg + 40 && acc < 0.1 && acc > -0.1) s->stable += 1; else s->stable = 0; }
			if (s->stable >= 2 || s->t > 200) { fprintf(stderr, "[ffb] %s RESULT level %.0f m: TAS=%.1f m/s = %.0f km/h IAS=%.0f km/h (%.0f mph TAS)\n", nm, tg, tas, tas * 3.6, ias, tas * 2.23694);
				s->stage++; s->stable = 0; if (s->stage > 5) { s->done = true; fprintf(stderr, "[ffb] %s DONE\n", nm); } else { s->integ = 8; s->t = 0; } }
			break; }
		case 2: case 4:
		{	s->tclimb += dt; if (s->tclimb <= dt * 1.5) { s->ias0 = ias; s->pcmd = 0; s->dias = 0; s->lias = 0; }
			static const double kp = getenv("BOB_FM_FB_KP") ? atof(getenv("BOB_FM_FB_KP")) : 0.05, kd = getenv("BOB_FM_FB_KD") ? atof(getenv("BOB_FM_FB_KD")) : 0.0, ki = getenv("BOB_FM_FB_KI") ? atof(getenv("BOB_FM_FB_KI")) : 0.002,
				ramp = getenv("BOB_FM_FB_RAMP") ? atof(getenv("BOB_FM_FB_RAMP")) : 6.0, fl = getenv("BOB_FM_FB_FLOOR") ? atof(getenv("BOB_FM_FB_FLOOR")) : 0.0;
			double tgt = s->ias0 - ramp * s->tclimb; if (tgt < cias) tgt = cias;
			const double err = ias - tgt; s->integ += err * dt * ki; if (s->integ > 18) s->integ = 18; if (s->integ < fl) s->integ = fl;
			{ const double raw = (s->lias > 0) ? (ias - s->lias) / dt : 0; s->lias = ias; s->dias += (raw - s->dias) * (dt / 0.5); }
			path = s->integ + kp * err + kd * s->dias; if (path > 20) path = 20; if (path < fl) path = fl;
			{ double dp = path - s->pcmd, up = 1.5 * dt, dn = 0.5 * dt; if (dp > up) dp = up; if (dp < -dn) dp = -dn; s->pcmd += dp; path = s->pcmd; }
			if (alt >= s->nextprint) { fprintf(stderr, "[ffb] %s climb tclimb=%.0f s alt=%.0f TAS=%.1f IAS=%.0f km/h ROC(10s)=%.2f m/s path=%.1f\n", nm, s->tclimb, alt, tas, ias, roc, path); s->nextprint += 500; }
			{ static double lp = -99; if (s->tclimb - lp >= 10) { lp = s->tclimb; fprintf(stderr, "[ffb] %s c10 t=%.0f alt=%.0f IAS=%.0f ROC=%.2f path=%.1f pitch=%.1f bank=%.0f\n", nm, s->tclimb, alt, ias, roc, path, double(SWord(a->pitch)) / 182.04, double(SWord(a->roll)) / 182.04); } }
			const double top = s->stage == 2 ? 5000 : 6000;
			if (alt >= top - 1) { fprintf(stderr, "[ffb] %s RESULT climb to %.0f m at IAS %.0f: tclimb=%.0f s (from 400 m, incl. the initial zoom)\n", nm, top, cias, s->tclimb); s->stage++; s->t = 0; s->stable = 0; s->lastv = tas; }
			break; }
	}
	if (s->done) { bool all = true; for (int i = 0; i < nst; i++) if (!st[i].done) all = false; if (all) { fflush(stderr); fflush(stdout); _exit(0); } }
	ACM.Clear(); ACM.Thrust(100); ACM.VelPitch(path * 182.04); ACM.Roll(0);
	if (s->t > 900 && !s->done) { fprintf(stderr, "[ffb] %s TIMEOUT stage %d\n", nm, s->stage); s->done = true; }
}

#endif

UWord AirStruc::CalcMaxPitchRate()
{
	if(classtype->aerobaticfactor == AEROBATIC_LOW)
		return(classtype->maxpitchrate);

	FP ff = 0.5 + FlyingFactor() / 512.0;
#if defined(BOB_LINUX)
	FP gmax = 7.0;
	if ((movecode == AUTO_COMBAT) && (Status.size == AIRSTRUCSIZE))
	{
		extern float bdg_g_limit(AirStrucPtr);
		const FP n = bdg_g_limit(AirStrucPtr(this));
		if (n - 1.0 < gmax * ff) gmax = (n < 2.0) ? 1.0 / ff : (n - 1.0) / ff;
	}
	ULong pitchrateMG = (1023000000.0 * gmax * ff) / FP(vel_);
#else
	ULong pitchrateMG = (1023000000.0 * 7.0 * ff) / FP(vel_);
#endif

	SWord maxrotrate = ANGLES_45Deg;
	switch(classtype->visible)
	{
		case SPIT:	maxrotrate = 46 * 182;	break;
		case HURR:	maxrotrate = 39 * 182;	break;
		case DEF:	maxrotrate = 29 * 182;	break;
		case ME109:	maxrotrate = 41 * 182;	break;
		case ME110:	maxrotrate = 40 * 182;	break;
		case JU87:	maxrotrate = 28 * 182;	break;
	}

 	FP maxpitchrate = ff * maxrotrate * vel_ * fly.pModel->AmbDensity / (0.0001225 * classtype->maxvel);

	if(maxpitchrate > pitchrateMG) 
		maxpitchrate = pitchrateMG;

	if(!fly.numinsag)
	{
		AircraftAnimData* adptr = (AircraftAnimData*) Anim;
		FP damage = FP(adptr->LEFTWINGOUT + adptr->LEFTWINGIN + adptr->RIGHTWINGIN + adptr->RIGHTWINGOUT) * (1.0 / 1024.0);
		maxpitchrate *= (1.0 - damage);
	}

	return((UWord)maxpitchrate);
}

#if BOB_LINUX
static bool bdg_is_bomber(AirStrucPtr u)
{
	const ShapeNum v = u->classtype->visible;
	return v == DO17 || v == HE11 || v == JU88 || v == JU87 || v == JU52;
}
extern long bdg_simtime_cs;
static FP bdg_wander(ULong h, int salt)
{
	const ULong k = h * (2654435761u + ULong(salt) * 40503u);
	const FP period = 2000.0 + FP((k >> 7) & 0x7ff) / 2047.0 * 2000.0, phase = FP((k >> 19) & 0x3ff) / 1023.0 * 6.2831853;
	return 8000.0 * sin(6.2831853 * FP(bdg_simtime_cs) / period + phase);
}
static void bdg_attack_offset(ACMAirStruc* me, AirStrucPtr unf, COORDS3D& t)
{
	static int s_no = -1; if (s_no < 0) s_no = getenv("BOB_NO_ATTACK_SPREAD") ? 1 : 0;
	if (s_no || !unf || !bdg_is_bomber(unf)) return;
	const ULong h = ULong(me->uniqueID.count) * 2654435761u;
	const FP lat = (FP((h >> 8) & 0xff) / 255.0 * 2.0 - 1.0) * 40000.0 + bdg_wander(h, 1);
	const FP ver = FP((h >> 16) & 0xff) / 255.0 * 40000.0 - 15000.0 + 0.5 * bdg_wander(h, 2);
	const FP d = FSqrt(me->Distance3DSquared(&unf->World));
	FP fade = (d - FP(INSIDEWEAPONSRANGE)) / (150000.0 - FP(INSIDEWEAPONSRANGE));
	MODMAXMIN(fade, 0.0, 1.0);
	const FP vh = FSqrt(FP(unf->vel_x) * FP(unf->vel_x) + FP(unf->vel_z) * FP(unf->vel_z));
	if (vh < 1.0) return;
	t.X = FP(t.X) + fade * lat * (-FP(unf->vel_z) / vh);
	t.Z = FP(t.Z) + fade * lat * ( FP(unf->vel_x) / vh);
	t.Y = FP(t.Y) + fade * ver;
}
static bool bdg_shared_target(AirStrucPtr me, AirStrucPtr unf, MobileItemPtr list)
{
	for (AirStrucPtr ac = AirStrucPtr(list); ac; ac = AirStrucPtr(ac->nextmobile))
		if (ac != me && ItemPtr(ac->ai.unfriendly) == ItemPtr(unf) && ac->movecode == AUTO_COMBAT && ac->nationality == me->nationality && !ac->Status.deaded)
			return true;
	return false;
}
long bdg_pursuit_count = 0;
long bdg_simtime_cs = 0;
void bdg_pursuit_offset(ACMAirStruc* me, AirStrucPtr unf, COORDS3D& t, MobileItemPtr list)
{
	if (!unf) return;
	if (bdg_is_bomber(unf)) { bdg_attack_offset(me, unf, t); return; }
	static int s_no = -1; if (s_no < 0) s_no = getenv("BOB_NO_PURSUIT_SPREAD") ? 1 : 0;
	if (s_no || unf->Status.size != AIRSTRUCSIZE || !list || !bdg_shared_target(AirStrucPtr(me), unf, list)) return;
	const FP d = FSqrt(me->Distance3DSquared(&unf->World));
	FP fade = (d - 50000.0) / (120000.0 - 50000.0);
	MODMAXMIN(fade, 0.0, 1.0);
	if (fade <= 0.0) return;
	const ULong h = ULong(me->uniqueID.count) * 2246822519u;
	const FP lat = (FP((h >> 5) & 0xff) / 255.0 * 2.0 - 1.0) * 30000.0 + bdg_wander(h, 3);
	const FP ver = FP((h >> 13) & 0xff) / 255.0 * 35000.0 - 10000.0 + 0.5 * bdg_wander(h, 4);
	const FP vh = FSqrt(FP(unf->vel_x) * FP(unf->vel_x) + FP(unf->vel_z) * FP(unf->vel_z));
	if (vh < 1.0) return;
	{ extern long bdg_pursuit_count; bdg_pursuit_count++; }
	t.X = FP(t.X) + fade * lat * (-FP(unf->vel_z) / vh);
	t.Z = FP(t.Z) + fade * lat * ( FP(unf->vel_x) / vh);
	t.Y = FP(t.Y) + fade * ver;
}
void bdg_pursuit_resteer(ACMAirStruc* me, MobileItemPtr list)
{
	if (!me->ai.unfriendly || me->ai.unfriendly->Status.size != AIRSTRUCSIZE) return;
	AirStrucPtr unf = AirStrucPtr(me->ai.unfriendly);
	if (bdg_is_bomber(unf)) return;
	COORDS3D p = unf->World;
	bdg_pursuit_offset(me, unf, p, list);
	if (p.X == unf->World.X && p.Y == unf->World.Y && p.Z == unf->World.Z) return;
	const SLong r = me->Range; me->InterceptandRange(&p); me->Range = r;
}
static long s_bdg_fire_t0[2048];
int bdg_bomber_phase(ACMAirStruc* me) { static int s_no = -1; if (s_no < 0) s_no = getenv("BOB_NO_ATTACK_SPREAD") ? 1 : 0; return s_no ? 0 : int((ULong(me->uniqueID.count) * 2654435761u >> 20) & 0xff); }
MANOEUVRE bdg_bomber_pass_done(ACMAirStruc* me, bool inside)
{
	static int s_no = -1; if (s_no < 0) s_no = getenv("BOB_NO_ATTACK_SPREAD") ? 1 : 0;
	if (s_no) return MANOEUVRE_SELECT;
	long& t0 = s_bdg_fire_t0[(ULong(me->uniqueID.count) * 2654435761u >> 9) & 2047];
	if (!inside) { t0 = 0; return MANOEUVRE_SELECT; }
	if (!t0) t0 = bdg_simtime_cs + 1;
	const ULong h = ULong(me->uniqueID.count) * 2246822519u;
	const long fire = 300 + long((h >> 9) & 0xff) * 300 / 255;
	if (bdg_simtime_cs - t0 < fire) return MANOEUVRE_SELECT;
	t0 = 0;
	if (getenv("BOB_TRACE_SPREAD")) fprintf(stderr, "[spread] id=%d breaks away after %.1f s\n", int(me->uniqueID.count), double(fire) / 100.0);
	return ((h >> 17) & 3) ? MANOEUVRE_BREAKLOW : MANOEUVRE_BREAKHIGH;
}
static void bdg_trace_spread(ACMAirStruc* me, AirStrucPtr unf)
{
	static int s_tr = -1; if (s_tr < 0) s_tr = getenv("BOB_TRACE_SPREAD") ? 1 : 0;
	static unsigned s_n = 0;
	if (!s_tr || !unf || !bdg_is_bomber(unf) || (s_n++ & 15)) return;
	const FP dx = FP(me->World.X - unf->World.X), dy = FP(me->World.Y - unf->World.Y), dz = FP(me->World.Z - unf->World.Z);
	const FP r = FSqrt(dx * dx + dy * dy + dz * dz);
	const FP vh = FSqrt(FP(unf->vel_x) * FP(unf->vel_x) + FP(unf->vel_z) * FP(unf->vel_z)) + 1e-6;
	const FP along = (dx * FP(unf->vel_x) + dz * FP(unf->vel_z)) / vh, side = (dx * -FP(unf->vel_z) + dz * FP(unf->vel_x)) / vh;
	fprintf(stderr, "[spread] id=%d unf=%d range=%.0f az=%.0f el=%.0f\n", int(me->uniqueID.count), int(unf->uniqueID.count), double(r / 100.0),
	        double(atan2(double(side), double(-along)) * 57.29578), double(atan2(double(dy), sqrt(double(along * along + side * side))) * 57.29578));
}
#endif

void	ACMAirStruc::SimpleTurningFight()
{
	if((ai.unfriendly) && (AirStrucPtr(ai.unfriendly)->classtype->aerobaticfactor == AEROBATIC_LOW))
	{
		SimpleTurningFightBomber();
		return;
	}

	switch(ai.ManStep)
	{
		case 0:
		{
			SetManoeuvreTime(1500);
			ai.ManStep = 1;
		}
		case 1:
		{
			COORDS3D	target;
			MODEL& MOD = *fly.pModel;
			ACMMODEL& ACM = *fly.pAcmModel;
			AirStrucPtr	unfriendly = *ai.unfriendly;
			SLong vx, vy, vz;
			SWord	reqdeltahdg,reqdeltahdg_sign;
			UWord	reqdeltahdg_pos;
			SWord	reqdeltapitch,reqdeltapitch_sign;
			UWord	reqdeltapitch_pos = 0xFFFF;
			
			if (!ai.unfriendly)		
				return;			

			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;

			AirStrucPtr unf = AirStrucPtr(ai.unfriendly);

			target.X = ai.unfriendly->World.X;
			target.Y = ai.unfriendly->World.Y;
			target.Z = ai.unfriendly->World.Z;
#if BOB_LINUX
			if (Distance3DSquared(&unf->World) > FP(INSIDEWEAPONSRANGE) * FP(INSIDEWEAPONSRANGE))
				bdg_pursuit_offset(this, unf, target, ACList);
			bdg_trace_spread(this, unf);
#endif
			InterceptandRange (&target);

			reqdeltahdg   =	HdgIntercept - hdg;
			Math_Lib.Pos (reqdeltahdg,reqdeltahdg_pos,reqdeltahdg_sign);
			SimpleMoveToThrust (ThrustfromFF());

			if((reqdeltahdg_pos < ANGLES_45Deg) && (Range < WEAPONSRANGE))
			{

				CalcLead(*this, *ai.unfriendly,vx,vy,vz, FALSE);
				target.X = ai.unfriendly->World.X + vx;
				target.Y = ai.unfriendly->World.Y + vy;
				target.Z = ai.unfriendly->World.Z + vz;
				InterceptandRange (&target);

				if(unf->classtype->aerobaticfactor > AEROBATIC_LOW)
				{
					reqdeltahdg   =	HdgIntercept - hdg;
					reqdeltapitch =	PitchIntercept - pitch;
					Math_Lib.Pos (reqdeltahdg,reqdeltahdg_pos,reqdeltahdg_sign);
					Math_Lib.Pos (reqdeltapitch,reqdeltapitch_pos,reqdeltapitch_sign);
#if defined(BOB_LINUX)
					{ static const int t_ = getenv("BOB_TRACE_MT") ? atoi(getenv("BOB_TRACE_MT")) : 0; if (t_ && int(uniqueID.count) == t_) fprintf(stderr, "[tf] lead=%ld,%ld,%ld tgt=%ld,%ld,%ld hi=%d pi=%d hdg=%d pitch=%d rdh=%d rdp=%d rng=%ld\n", long(vx),long(vy),long(vz),long(target.X),long(target.Y),long(target.Z),int(HdgIntercept),int(PitchIntercept),int(hdg),int(pitch),int(reqdeltahdg),int(reqdeltapitch),long(Range)); }
#endif
				
					if(reqdeltapitch != 0)
					{
						SWord DesRoll = Math_Lib.arctan(reqdeltahdg, reqdeltapitch);
						SimpleMoveToRoll(DesRoll);
					}

					SWord sin_roll, cos_roll;
					Math_Lib.high_sin_cos(roll, sin_roll, cos_roll);
					FP MaxDeltaPitch = (FP)CalcMaxPitchRate() * (FP)Timer_Code.FRAMETIME / (100.0 * 32768.0);
					FP MaxDeltaYaw   = MaxDeltaPitch * sin_roll;
					MaxDeltaPitch	 = MaxDeltaPitch * cos_roll;

					SWord	maxdeltapitch_sign, maxdeltayaw_sign;
					UWord	maxdeltapitch_pos,  maxdeltayaw_pos;
					Math_Lib.Pos((SWord)MaxDeltaPitch, maxdeltapitch_pos, maxdeltapitch_sign);
					Math_Lib.Pos((SWord)MaxDeltaYaw  , maxdeltayaw_pos,   maxdeltayaw_sign);
					FP factor1 = 1, factor2 = 1;
					if(maxdeltapitch_pos > reqdeltapitch_pos) factor1 = reqdeltapitch_pos / maxdeltapitch_pos;
					if(maxdeltayaw_pos   > reqdeltahdg_pos)   factor2 = reqdeltahdg_pos / maxdeltayaw_pos;
					if(factor1 > factor2) factor1 = factor2;
					pitch += SWord((FP)MaxDeltaPitch * (FP)factor1);
					hdg   += SWord((FP)MaxDeltaYaw   * (FP)factor1);
					fly.cpitch = pitch;

					hdg -= (Angles) CalcHdg ();
				}
				else
				{
					PitchIntercept -= SByte(timeofday * 2);
					HdgIntercept   += SByte(timeofday);
					AutoCalcPitch();
					SLong desroll = 5 * SWord(HdgIntercept - hdg);
					MODLIMIT(desroll, ANGLES_60Deg);
					SimpleMoveToRoll(desroll);
				}
			}
			else
			{
					AutoCalcPitch();
					SLong desroll = 10 * SWord(HdgIntercept - hdg);
					MODLIMIT(desroll, ANGLES_75_5Deg);
					SimpleMoveToRoll(desroll);
			}
			
			if	(ai.manoeuvre != MANOEUVRE_DIVEANDZOOM)
			{
				if((reqdeltahdg_pos < ANGLES_10Deg) && (reqdeltapitch_pos < ANGLES_10Deg))
				{
					advantage = TRUE;
					disadvantage = FALSE;
					MoraleMod();
					SetManoeuvreTime (1000);
				}

				if (		(fly.leadflight)					
						&&	 (fly.leadflight->ai.manoeuvre == MANOEUVRE_TOPCOVER)
					)
						ai.manoeuvre = MANOEUVRE_SELECT;

				if(!TimeLeft())
				{
					if(    (World.Y < FT_1000)
						|| (Range > ENGAGERANGE)
						|| (pitch > ANGLES_30Deg)
						|| (pitch < ANGLES_330Deg) )
						ai.manoeuvre = MANOEUVRE_SELECT;
				}
				if((unf->classtype->aerobaticfactor != AEROBATIC_LOW) && (Math_Lib.rnd(65536) < (256 - FlyingFactor()) / 16))
					ai.manoeuvre = MANOEUVRE_SCISSORS;
			}
		}
	}
}				

void ACMAirStruc::SimpleTurningFightBomber()
{
	switch(ai.ManStep)
	{
		case 0:
		{
			SetManoeuvreTime(1500);
			ai.ManStep = 1;
		}
		case 1:
		{
			AirStrucPtr	unf = AirStrucPtr(ai.unfriendly);
			if(!unf)
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
				return;
			}

#if BOB_LINUX
			{
				static int s_no = -1; if (s_no < 0) s_no = getenv("BOB_NO_ATTACK_SPREAD") ? 1 : 0;
				const bool far = Distance3DSquared(&unf->World) > FP(INSIDEWEAPONSRANGE) * FP(INSIDEWEAPONSRANGE);
				SimpleMoveToThrust((s_no || !far) ? 100 : 90 + int((ULong(uniqueID.count) * 2654435761u >> 23) % 11));
			}
#else
			SimpleMoveToThrust(100);
#endif

			if(Distance3DSquared(&unf->World) < FP(INSIDEWEAPONSRANGE) * FP(INSIDEWEAPONSRANGE))
			{
				SLong dx, dy, dz;
				CalcLead(this, unf, dx, dy, dz, FALSE);
				despos.X = unf->World.X + dx;
				despos.Y = unf->World.Y + dy;
				despos.Z = unf->World.Z + dz;
			}
			else
			{
				FP deltas = FP(unf->vel_x) * FP(unf->World.X - World.X) + FP(unf->vel_y) * FP(unf->World.Y - World.Y) + FP(unf->vel_z) * FP(unf->World.Z - World.Z);
				deltas /= FP(unf->vel_);
				FP deltav = FP(vel_x) * FP(unf->vel_x) + FP(vel_y) * FP(unf->vel_y) + FP(vel_z) * FP(unf->vel_z);
				deltav = deltav / FP(unf->vel_) - FP(unf->vel_);
				FP time = 1.25 * deltas / deltav;
				if(deltav < 0)
					time = 0;
				else
					MODMAXMIN(time, 0, 100); 
				despos = unf->World;
				despos.X = FP(despos.X) + time * FP(unf->vel_x);
				despos.Y = FP(despos.Y) + time * FP(unf->vel_y);
				despos.Z = FP(despos.Z) + time * FP(unf->vel_z);
#if BOB_LINUX
				bdg_pursuit_offset(this, unf, despos, ACList);
#endif
			}
#if BOB_LINUX
			bdg_trace_spread(this, unf);
#endif
			
			InterceptandRange(&despos);

			if(Range < INSIDEWEAPONSRANGE)
			{
#if BOB_LINUX
				const int ph = bdg_bomber_phase(this);
				FP delta = (448.0 - ai.combatskill) * SByte(timeofday * 2 + ph) / 128.0;
				PitchIntercept += delta;
				delta = (448.0 - ai.combatskill) * SByte(timeofday + 3 * ph) / 128.0;
				HdgIntercept += delta;
#else
				FP delta = (448.0 - ai.combatskill) * SByte(timeofday * 2) / 128.0;
				PitchIntercept += delta;
				delta = (448.0 - ai.combatskill) * SByte(timeofday) / 128.0;
				HdgIntercept += delta;
#endif
			}
#if BOB_LINUX
			{ const MANOEUVRE brk = bdg_bomber_pass_done(this, Range < INSIDEWEAPONSRANGE); if (brk != MANOEUVRE_SELECT) { ai.manoeuvre = brk; ai.ManStep = PHASE0; return; } }
#endif
			AutoCalcPitch();
			SLong desroll = 5 * SWord(HdgIntercept - hdg);
			MODLIMIT(desroll, ANGLES_75_5Deg);
			SimpleMoveToRoll(desroll);

			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}				

void	ACMAirStruc::SimpleTurnWithPitchChange(ANGLES	HdgIntercept, Bool sitbehindtarget,COORDS3D	target)
{
		SimpleTurnFightSub(HdgIntercept, sitbehindtarget, ANGLES_0Deg, target);

}

void	ACMAirStruc::SimpleTurnFightSub(ANGLES	HdgIntercept, Bool sitbehindtarget, ANGLES	deltapitch,COORDS3D	target)
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;
	AirStrucPtr	unfriendly = *ai.unfriendly;

	SLong temp_range;
	temp_range = Range; 	

	SWord	reqdeltahdg,reqdeltahdg_sign;
	UWord	reqdeltahdg_pos;
	SWord	reqdeltapitch,reqdeltapitch_sign;
	UWord	reqdeltapitch_pos;
	FP desiredturn;
	SLong		time;

	reqdeltahdg = 	hdg - HdgIntercept;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			SimpleMoveToThrust (ThrustfromFF());
			SetManoeuvreTime (1000);
			ACM.maxdeltaforclosework = 0.0;
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			ACM.MinHeight (FT_2000);
 			Math_Lib.Pos (reqdeltahdg,reqdeltahdg_pos,reqdeltahdg_sign);
			reqdeltapitch = PitchIntercept - fly.cpitch;
			Math_Lib.Pos (reqdeltapitch,reqdeltapitch_pos,reqdeltapitch_sign);

			ANGLES delta = unfriendly->hdg + ANGLES_180Deg + ANGLES_30Deg - hdg;

			{
				if (sitbehindtarget)
					SlowDown(reqdeltahdg_pos);
	
				SimpleTurnFightTargetNotOnNose(reqdeltahdg, reqdeltapitch, reqdeltapitch_sign, reqdeltapitch_pos, deltapitch);

				if  (		(!ManoeuvreTimeLeft())
					)
				{
					if	(ACM.maxdeltaforclosework <= 0.1)
						ai.manoeuvre = MANOEUVRE_SELECT;
					else
					{
						if (		(fly.leadflight)					
								&&	 (fly.leadflight->ai.manoeuvre == MANOEUVRE_TOPCOVER)
							)
						{
								ai.manoeuvre = MANOEUVRE_SELECT;
						}else
						{
							advantage = TRUE;
							disadvantage = FALSE;
							MoraleMod();
							SetManoeuvreTime (1000);
						}
					}
				}
			}
		}
	}

}
void	ACMAirStruc::SimpleTurnFightTargetNotOnNose(SWord	reqdeltahdg, SWord	reqdeltapitch, SWord	reqdeltapitch_sign, UWord	reqdeltapitch_pos, ANGLES	deltapitch)
{

	SWord delta;
	SWord reqroll;
	SWord dpitch;

	SWord PI = PitchIntercept;
	if  (		(PI < 0)
			&&	(Range > WEAPONSRANGE)
		)
		PI = 0;
	delta = PI + deltapitch;
	if  (		(delta < ANGLES_0Deg)
			&&	(ai.manoeuvre != MANOEUVRE_DIVEANDZOOM)
			&&	(deltapitch << ANGLES_180Deg)
			&&	(		(Range > WEAPONSRANGE)
						
				)
		)	
		delta = ANGLES_0Deg;
	reqdeltapitch = 	delta - fly.cpitch;
	Math_Lib.Pos (reqdeltapitch,reqdeltapitch_pos,reqdeltapitch_sign);
	if (reqdeltapitch_pos > ANGLES_40Deg)
		dpitch = ANGLES_40Deg;
	else
		dpitch = reqdeltapitch_pos;
	if (reqdeltapitch_sign < 0)
		dpitch = - dpitch;

	
	SimpleMoveToHdg (HdgIntercept);	
	PitchIntercept = (Angles) dpitch;
	AutoCalcPitch();
}

Bool	ACMAirStruc::ChkAtDesiredHdg (ANGLES desiredhdg,ANGLES target)

{
	SWord deltahdg;
	UWord	deltahdg_pos;
	SWord	deltahdg_sign;

	deltahdg = desiredhdg -	hdg;
	Math_Lib.Pos (((SWord)deltahdg),deltahdg_pos,deltahdg_sign);
	if (deltahdg_pos < target)
	{
		return (TRUE);
	}else
	{
		return (FALSE);
	}
}
Bool	ACMAirStruc::ChkAtDesiredRoll (ANGLES desiredroll,ANGLES target)

{
	SWord deltaroll;
	UWord	deltaroll_pos;
	SWord	deltaroll_sign;

	deltaroll = desiredroll -	roll;
	Math_Lib.Pos (((SWord)deltaroll),deltaroll_pos,deltaroll_sign);
	if (deltaroll_pos < target)
	{
		return (TRUE);
	}else
	{
		return (FALSE);
	}
}
 
SWord	ACMAirStruc::DesiredPitchChk (ANGLES desiredpitch,ANGLES target)

{
	SWord deltapitch;
	UWord	deltapitch_pos;
	SWord	deltapitch_sign;

	deltapitch = desiredpitch -	fly.cpitch;
	Math_Lib.Pos (((SWord)deltapitch),deltapitch_pos,deltapitch_sign);
	if (deltapitch_pos < target)
	{
		return (TRUE);
	}else
	{
		return (FALSE);
	}


}
SWord	ACMAirStruc::DesiredAcPitchChk (ANGLES desiredpitch,ANGLES target)

{
	SWord deltapitch;
	UWord	deltapitch_pos;
	SWord	deltapitch_sign;

	deltapitch = desiredpitch -	pitch;
	Math_Lib.Pos (((SWord)deltapitch),deltapitch_pos,deltapitch_sign);
	if (deltapitch_pos < target)
	{
		return (TRUE);
	}else
	{
		return (FALSE);
	}


}

Bool	ACMAirStruc::ChkAtDesiredAcHdg (ANGLES desiredhdg,ANGLES target)

{
	SWord deltahdg;
	UWord	deltahdg_pos;
	SWord	deltahdg_sign;

	deltahdg = desiredhdg -	hdg;
	Math_Lib.Pos (((SWord)deltahdg),deltahdg_pos,deltahdg_sign);
	if (deltahdg_pos < target)
	{
		return (TRUE);
	}else
	{
		return (FALSE);
	}
}

void  ACMAirStruc::SimpleMakeForFriendly()
{
}
void  ACMAirStruc::SimpleImmelmann()
{
}

void  ACMAirStruc::SimpleGainSpeed()
{
	SWord 	deltaroll;
	UWord	deltaroll_pos;
	SWord	deltaroll_sign;
	
	switch (ai.ManStep)
	{
		case PHASE0:
		{
			SetManoeuvreTime (500);
 			SimpleMoveToThrust (100);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			SimpleMoveToRoll (ANGLES_0Deg);
			if (World.Y < FT_1000)
				PitchIntercept =  ANGLES_0Deg;
			else
				PitchIntercept =  ANGLES_350Deg;
			AutoCalcPitch();

			if  (!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;

			break;
		}
	}
}

void	ACMAirStruc::SimpleLeadUnFriendly ()
{

	COORDS3D	target;
	SLong		t,actualrange;
	AirStrucPtr	unfriendly = *ai.unfriendly;

			target.X = ai.unfriendly->World.X;
			target.Y = ai.unfriendly->World.Y;
			target.Z = ai.unfriendly->World.Z;
			InterceptandRange (&target);
			actualrange = Range;

 			SLong deltax = vel_x - unfriendly->vel_x;
 			SLong deltay = vel_y - unfriendly->vel_y;
 			SLong deltaz = vel_z - unfriendly->vel_z;
 			Math_Lib.Intercept (deltax,deltay,deltaz,Range,HdgIntercept,PitchIntercept);
 			if (Range != 0)
 			{
 				t = actualrange / (Range * 10000);
 			}else
 			{
 				t = 0;
 			}
 			if (t >20000)
 			t = 0;
 
 			target.X = ai.unfriendly->World.X + (unfriendly->vel_x * t / 10000);
 			target.Y = ai.unfriendly->World.Y + (unfriendly->vel_y * t / 10000);
 			target.Z = ai.unfriendly->World.Z + (unfriendly->vel_z * t / 10000);
			InterceptandRange (&target);
			AutoCalcPitch();
			SimpleMoveToHdg (HdgIntercept);

}

void	ACMAirStruc::SimpleGatherSpeed ()

{
	COORDS3D	target;

		target.X = ai.unfriendly->World.X;
		target.Y = ai.unfriendly->World.Y;
		target.Z = ai.unfriendly->World.Z;
		InterceptandRange (&target);
		PitchIntercept = ANGLES_330Deg;
		AutoCalcPitch();
 		SimpleMoveToHdg (HdgIntercept);
}

void ACMAirStruc::SimpleTopCover ()
{
	if(formpos == 0)
	{
		switch(ai.ManStep)
		{
			case PHASE0:
			{
				SimpleMoveToThrust(90);
				ai.desiredroll = Angles(ANGLES_30Deg - ANGLES_60Deg * Math_Lib.rnd(2));
				SetManoeuvreTime(3000);
				ai.ManStep = PHASE1;
			}
			
			case PHASE1:
			{
				SimpleMoveToRoll(ai.desiredroll);
				PitchIntercept = BestClimbAngle();
				AutoCalcPitch();
				
				if(!TimeLeft())
				{
					if(AllOnTopCover())			
						Art_Int.AllBreakOff(this);
					else						
						SetManoeuvreTime(1500);
				}
			}
		}
	}
	else
	{
		switch(ai.ManStep)
		{
			case PHASE0:
			{
				ai.ManStep = PHASE1;
			}

			case PHASE1:
			{
		  		AirStrucPtr lead = FindGroupLeader();
				if(lead == Persons2::PlayerGhostAC)
					Art_Int.BreakOff(this);

				lead = FindLeadCandidate();
				SimpleFlyWing(lead);
			}
		}

	}

}

void ACMAirStruc::SimpleForceTopCover()
{
	AirStrucPtr lead = Leader();
	if(formpos)
		for(AirStrucPtr ld = fly.leadflight; (ld) && (!lead); ld = ld->fly.nextflight)
			if(ld->ai.manoeuvre == MANOEUVRE_FORCETOPCOVER)
				lead = ld;

	if((lead) && (lead->ai.manoeuvre == MANOEUVRE_FORCETOPCOVER))
	{
		SimpleFlyWing(lead);
		return;
	}

	AirStrucPtr coveree = NULL;
	for(lead = FindFormpos0(); (lead) && (!coveree); lead = lead->fly.nextflight)
		if(lead->ai.manoeuvre != MANOEUVRE_FORCETOPCOVER)
			coveree = lead;

	if(!formpos)
	{
		if(fly.leadflight)
		{
			lead = fly.leadflight->GetLeadAc();
			if((lead->movecode == AUTO_COMBAT) || (lead->movecode == AUTO_PRECOMBAT))
				if(lead->ai.manoeuvre != MANOEUVRE_FORCETOPCOVER)
					coveree = lead;
		}
			
		if(!coveree)
		{
			lead = Art_Int.FindEscort(this);
			if(lead)
			{
				lead = lead->GetLeadAc();
				if((lead->movecode == AUTO_COMBAT) || (lead->movecode == AUTO_PRECOMBAT))
					if(lead->ai.manoeuvre != MANOEUVRE_FORCETOPCOVER)
						coveree = lead;
			}
		}
	}

	if(!coveree)
	{
		if(follower)
			_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_ALLGOHOME, MSG_DISENGAGE_DELAY_LP_RPT, *this, NULL, Follower()));

		for(AirStrucPtr nf = this; nf; nf = nf->fly.nextflight)
			for(AirStrucPtr ac = nf; ac; ac = ac->Follower())
			{
				ac->SetUnfriendly(NULL);
				ac->movecode = AUTO_FOLLOWWP;
				ac->information = IF_OUT_POS;
				ac->manoeuvretime = 0;
				ac->ai.manoeuvre = MANOEUVRE_SELECT;
			}
		return;
	}

	if(coveree->ai.manoeuvre == MANOEUVRE_TOPCOVER)
		ai.manoeuvre = MANOEUVRE_SELECT;

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			fly.thrustpercent = 90;
			ai.desiredalt = coveree->World.Y + FT_2500;
			ai.ManStep = PHASE1;
			SetManoeuvreTime(3000);
		}

		case PHASE1:
		{
			InterceptandRange(coveree);

			SimpleMoveToHdg(HdgIntercept);
			if(SWord(roll) > ANGLES_60Deg)
				roll = Angles(ANGLES_60Deg);
			if(SWord(-roll) > ANGLES_60Deg)
				roll = Angles(-ANGLES_60Deg);

			FP fpitch = FP(ai.desiredalt - World.Y) / FP(FT_100);
			MODLIMIT(fpitch, FP(vel_) / FP(classtype->bestclimbvel));
			PitchIntercept = Angles(SWord(FP(CalcBestClimbPitch()) * fpitch));
			AutoCalcPitch();

			if(!TimeLeft())
			{
				if(coveree->movecode == AUTO_FOLLOWWP)
				{
					if(follower)
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_ALLGOHOME, MSG_DISENGAGE_DELAY_LP_RPT, *this, NULL, Follower()));

					for(AirStrucPtr nf = this; nf; nf = nf->fly.nextflight)
						for(AirStrucPtr ac = nf; ac; ac = ac->Follower())
						{
							ac->SetUnfriendly(NULL);
							ac->movecode = AUTO_FOLLOWWP;
							ac->information = IF_OUT_POS;
							ac->manoeuvretime = 0;
						}
					return;
				}

				int numusfighting = 0;
				for(AirStrucPtr ld = coveree; ld; ld = ld->fly.nextflight)
					for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
						if(		((ac->movecode == AUTO_PRECOMBAT) || (ac->movecode == AUTO_COMBAT))
							&&	(ac->ai.manoeuvre != MANOEUVRE_FORCETOPCOVER) && (ac->ai.manoeuvre != MANOEUVRE_DISENGAGED)	)
							numusfighting++;

				int numthemfighting = 0;
				AirStrucPtr ld;
				if(coveree->ai.attacker)
				for(ld = coveree->ai.attacker->GetLeadAc(); ld; ld = ld->fly.nextflight)
					for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
						if(		((ac->movecode == AUTO_PRECOMBAT) || (ac->movecode == AUTO_COMBAT))
							&&	(ac->ai.manoeuvre != MANOEUVRE_FORCETOPCOVER) && (ac->ai.manoeuvre != MANOEUVRE_DISENGAGED)	)
							numthemfighting++;

				if(		(coveree->ai.unfriendly) && (coveree->ai.unfriendly->Status.size == AIRSTRUCSIZE)
					&&	((!coveree->ai.attacker) || (AirStrucPtr(coveree->ai.unfriendly)->GetLeadAc() != coveree->ai.attacker->GetLeadAc()))	)
					for(ld = AirStrucPtr(coveree->ai.unfriendly)->GetLeadAc(); ld; ld = ld->fly.nextflight)
						for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
							if(		((ac->movecode == AUTO_PRECOMBAT) || (ac->movecode == AUTO_COMBAT))
								&&	(ac->ai.manoeuvre != MANOEUVRE_FORCETOPCOVER) && (ac->ai.manoeuvre != MANOEUVRE_DISENGAGED)	)
								numthemfighting++;

				if(3 * numthemfighting > 4 * numusfighting)
				{
					AirStrucPtr trg = NULL;
					for(AirStrucPtr nf = coveree; (nf) && (!trg); nf = nf->fly.nextflight)
						for(AirStrucPtr ac = nf; (ac) && (!trg); ac = ac->Follower())
							if((ac->ai.attacker) && (ac->ai.attacker->Status.size == AIRSTRUCSIZE))
								trg = AirStrucPtr(ac->ai.attacker);
					if(!trg)
						for(AirStrucPtr nf = coveree; (nf) && (!trg); nf = nf->fly.nextflight)
							for(AirStrucPtr ac = nf; (ac) && (!trg); ac = ac->Follower())
								if((ac->ai.unfriendly) && (ac->ai.unfriendly->Status.size == AIRSTRUCSIZE))
									trg = AirStrucPtr(ac->ai.unfriendly);

					if(trg)
					{	
						if((nationality == NAT_RAF) && (follower))
							_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_FIGHTERSNEEDHELP, MSG_ADVISEATTACK, *this, trg, Follower()));
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_ENGAGEBANDIT, MSG_STATUSREPORT, *this, trg, coveree));
				
						for(AirStrucPtr nf = this; nf; nf = nf->fly.nextflight)
							for(AirStrucPtr ac = nf; ac; ac = ac->Follower())
							{
								AirStrucPtr cnf, cac;
								AirStrucPtr mytarget = NULL;
								for(cnf = coveree; (cnf) && (!mytarget); cnf = cnf->fly.nextflight)
									for(cac = cnf; (cac) && (!mytarget); cac = cac->Follower())
										if((cac->ai.attacker) && (cac->ai.attacker->Status.size == AIRSTRUCSIZE) && (!AirStrucPtr(cac->ai.attacker)->ai.attacker))
											mytarget = AirStrucPtr(cac->ai.attacker);

								for(cnf = coveree; (cnf) && (!mytarget); cnf = cnf->fly.nextflight)
									for(cac = cnf; (cac) && (!mytarget); cac = cac->Follower())
										if((cac->ai.attacker) && (cac->ai.attacker->Status.size == AIRSTRUCSIZE))
											mytarget = AirStrucPtr(cac->ai.attacker);

								if(!mytarget)
									mytarget = trg;

								ac->SetUnfriendly(mytarget);
								ac->ai.manoeuvre = MANOEUVRE_SELECT;
								ac->ai.ManStep = PHASE0;
							}
					}
				}
				else
					ai.ManStep = PHASE0;
			}
			break;
		}
	}
}

void	ACMAirStruc::SimpleTightClimbingTurn (ANGLES desiredpitch)
{
 
 	SWord	deltapitch;
 
 	deltapitch = desiredpitch - fly.cpitch;
 	PitchIntercept = desiredpitch; 
 	SimpleTightTurnSubSub (deltapitch);
 
}

void ACMAirStruc::SimpleLookAround ()
{
	switch (ai.ManStep)
	{
		case PHASE0:
		{
 			SimpleMoveToThrust (100);
			if(formpos == 0)
				SetManoeuvreTime(3000);
			else
				SetManoeuvreTime(1500);
			ai.desiredroll = - (ANGLES)ANGLES_45Deg + (Angles)(ANGLES_90Deg * Math_Lib.rnd(2)); 
			ai.ManStep = PHASE1;
		}

		case PHASE1:
		{
			if(!formpos)
			{
				AirStrucPtr buddy = fly.leadflight;
				if(!buddy)
					buddy = FindBuddy();;
				if(buddy)
				{
					despos = buddy->World;
					InterceptandRange(&despos);
					SWord reqdeltahdg = hdg - HdgIntercept;
			 		SWord reqroll = FindRequiredRoll(reqdeltahdg, CombatReqBankData);
					MODLIMIT(reqroll, ANGLES_45Deg);
					SimpleMoveToRoll(reqroll);
					AutoCalcPitch();
				}
				else
				{
					SimpleMoveToRoll(ai.desiredroll);
					PitchIntercept = BestClimbAngle();
					AutoCalcPitch();
				}
			}
			else
			{
				despos = FindFormpos0()->World;
				InterceptandRange(&despos);
				SWord reqdeltahdg = hdg - HdgIntercept;
			 	SWord reqroll = FindRequiredRoll(reqdeltahdg, CombatReqBankData);
				MODLIMIT(reqroll, ANGLES_45Deg);
				SimpleMoveToRoll(reqroll);
				AutoCalcPitch();
			}

			if (!ManoeuvreTimeLeft())
			{
		    	ai.ManStep = PHASE0;
				if(formpos == 0)
				{
					if(AllButLdrNotOnCombat ())
						ai.manoeuvre = MANOEUVRE_TOPCOVER;
					else
						ai.manoeuvre = MANOEUVRE_LOOKROUND;
				}
				else
					if(FindFormpos0()->ai.manoeuvre == MANOEUVRE_TOPCOVER)
						ai.manoeuvre = MANOEUVRE_TOPCOVER;
					else
						Art_Int.AttackSpareInLeadersGroup(*this);	
 			}

			break;
		}
	}
}

void ACMAirStruc::SimpleBarrelRollAttack ( )

{
	SimpleScissors ( );
}

void ACMAirStruc::SimpleScissors ( )

{
	
	switch (ai.ManStep)
	{
		case PHASE0:
		{
 			SimpleMoveToThrust (100);
			SetManoeuvreTime (1500);
			ai.ManStep = PHASE1;
			ai.desiredhdg = hdg + ANGLES_120Deg; 
		}
		case PHASE1:
		{
			if (!ManoeuvreTimeLeft())
			{
				ai.ManStep = PHASE3;
			}
			PitchIntercept = ANGLES_2Deg;
			AutoCalcPitch();
			if (SimpleMoveToDesiredHdg (ai.desiredhdg,ANGLES_100Deg))
			{
				ai.ManStep = PHASE2;
				ai.desiredhdg = hdg - ANGLES_240Deg; 
			}
			break;
		}
		case PHASE2:
		{
			if (!ManoeuvreTimeLeft())
			{
				ai.ManStep = PHASE3;
			}
			PitchIntercept = ANGLES_2Deg;
			AutoCalcPitch();
			if (SimpleMoveToDesiredHdg (ai.desiredhdg,ANGLES_100Deg))
			{
				ai.ManStep = PHASE1;
				ai.desiredhdg = hdg + ANGLES_240Deg; 
			}
			break;
		}
		case PHASE3:
		{

			ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}


}

void ACMAirStruc::SimpleMildScissors ( )

{
	
	switch (ai.ManStep)
	{
		case PHASE0:
		{
 			SimpleMoveToThrust (100);
			SetManoeuvreTime (1500);
			ai.ManStep = PHASE1;
			ai.desiredhdg = hdg - ANGLES_15Deg; 
		}
		case PHASE1:
		{
			if (!ManoeuvreTimeLeft())
			{
				ai.ManStep = PHASE3;
			}
			PitchIntercept = ANGLES_0Deg;
			AutoCalcPitch();
			if (SimpleMoveToDesiredHdg (ai.desiredhdg,ANGLES_5Deg))
			{
				ai.ManStep = PHASE2;
				ai.desiredhdg = hdg + ANGLES_30Deg; 
			}
			break;
		}
		case PHASE2:
		{
			if (!ManoeuvreTimeLeft())
			{
				ai.ManStep = PHASE3;
			}
			PitchIntercept = ANGLES_0Deg;
			AutoCalcPitch();
			if (SimpleMoveToDesiredHdg (ai.desiredhdg,ANGLES_5Deg))
			{
				ai.ManStep = PHASE1;
				ai.desiredhdg = hdg - ANGLES_30Deg; 
			}
			break;
		}
		case PHASE3:
		{

			ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}

}
Bool	ACMAirStruc::SimpleMoveToDesiredHdg (ANGLES desiredhdg,ANGLES target)

{
	Bool	retval;

	SimpleMoveToHdg (desiredhdg);
	retval = ChkAtDesiredHdg (desiredhdg,target);
	return (retval);
}

void	ACMAirStruc::SimpleMoveToHdg (ANGLES desiredhdg)
 
{
 	SWord	reqdeltahdg, reqdeltahdg_sign;
	UWord	reqdeltahdg_pos;
 	SWord	reqroll,deltaroll;
 
 	reqdeltahdg = 	hdg - desiredhdg;
 	Math_Lib.Pos ((SWord) reqdeltahdg, reqdeltahdg_pos,reqdeltahdg_sign);
 	reqroll = FindRequiredRoll (reqdeltahdg,CombatReqBankData);
 
	ai.desiredroll = (Angles) reqroll;
	SimpleMoveToRoll (reqroll);
}

void	AirStruc::SimpleMoveToRoll (SWord desiredroll)

{

	roll += (Angles) (RequiredDRollSub (desiredroll));
}

SWord	ACMAirStruc::SimpleMoveToDesiredPitch (ANGLES desiredpitch,ANGLES target)

{
	SWord	retval;


	PitchIntercept = desiredpitch;
	AutoCalcPitch();
	retval = DesiredPitchChk (desiredpitch,target);
	return (retval);


}

void ACMAirStruc::SimpleFlyWing(AirStrucPtr lead, ANGLES relhdg, int dist)
{
	const SLong aimtime = 250;
	COORDS3D aimworld;
	if(relhdg == ANGLES_0Deg)
		aimworld = *PositionWRTLeader(lead);
	else
	{
		relhdg += lead->hdg;
		Float sin, cos;
		Math_Lib.high_sin_cos(relhdg, sin, cos);
		aimworld.X = lead->World.X + sin * Float(dist);
		aimworld.Y = lead->World.Y;
		aimworld.Z = lead->World.Z + cos * Float(dist);
	}
	if(lead->vel_ < classtype->minvel) 
		aimworld.Y += 15000;

	aimworld.X += (lead->vel_x * aimtime) / 10000;
	aimworld.Y += (lead->vel_y * aimtime) / 10000;
	aimworld.Z += (lead->vel_z * aimtime) / 10000;
	InterceptandRange(&aimworld);
	AutoCalcPitch();
	SWord desroll = FindRequiredRoll (hdg - HdgIntercept, CombatReqBankData);
	SimpleMoveToRoll(desroll);

	SLong desvel = lead->vel_ + (Range - (lead->vel_ * aimtime) / 10000) * 100;
	if(desvel < classtype->minvel)
		desvel = classtype->minvel;
	if(vel_ < desvel)
		SimpleMoveToThrust(100);
	else
		SimpleMoveToThrust(0);
}

void ACMAirStruc::SimpleStraightandLevel ( )

{
	SWord 	deltaroll;
	UWord	deltaroll_pos;
	SWord	deltaroll_sign;
	
	switch (ai.ManStep)
	{
		case PHASE0:
		{
			SetManoeuvreTime (2000);
			ai.ManStep = PHASE1;
	 		ai.desiredroll = ANGLES_0Deg;
		}
		case PHASE1:
		{
			if (vel_ < MPH250)
				SimpleMoveToThrust (80);
			else
				SimpleMoveToThrust (0);

			if (World.Y < FT_1000)
				PitchIntercept = ANGLES_4Deg;
			else
				PitchIntercept = ANGLES_0Deg;
			AutoCalcPitch();

			deltaroll = (SWord) (ai.desiredroll - roll);
			SimpleMoveToRoll (ai.desiredroll);
			Math_Lib.Pos (deltaroll,deltaroll_pos,deltaroll_sign);
			if (deltaroll_pos <ANGLES_2Deg)
			{
				ai.ManStep = PHASE2;
			}

			if (!ManoeuvreTimeLeft())
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
			break;

		}
		case PHASE2:
		{
			if (vel_ < MPH250)
				SimpleMoveToThrust (80);
			else
				SimpleMoveToThrust (0);

			if (World.Y < FT_1000)
				PitchIntercept = ANGLES_10Deg;
			else
				PitchIntercept = ANGLES_0Deg;
			AutoCalcPitch();
			SimpleMoveToRoll (ai.desiredroll);
			if (!ManoeuvreTimeLeft())
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
			break;

		}

	}

}

void ACMAirStruc::SimpleAcmSideSlip ( )

{
	
	SimpleSustainedTurn ();
}

void ACMAirStruc::SimpleSpinRecovery ()
{
	SimpleSustainedTurn ();

}
void ACMAirStruc::SimpleSpinOut ( )

{
	SWord	deltaroll;
	UWord	deltayaw_pos;
	SWord	deltayaw_sign;


	
	SLong groundlevel = _Collide.LowestSafeAlt(this,
											this->pitch,
											this->roll);


	switch (ai.ManStep)
	{
		case PHASE0:
		{
 			SimpleMoveToThrust (1);
			ai.ManStep = PHASE1;
			SetManoeuvreTime (600);
			ai.desiredroll = ANGLES_45Deg;
		}
		case PHASE1:
		{
			if ((World.Y - groundlevel) < FT_1000)
				PitchIntercept =  ANGLES_8Deg;
			else
				PitchIntercept =  ANGLES_305Deg;

			AutoCalcPitch();
			SimpleMoveToRoll (ai.desiredroll);
			if (!ManoeuvreTimeLeft())
			{
				ai.desiredroll = ANGLES_0Deg;
				ai.ManStep = PHASE2;
				SetManoeuvreTime (400);
			}

			break;
		}
		case PHASE2:
		{
			if ((World.Y - groundlevel) < FT_1000)
				PitchIntercept =  ANGLES_8Deg;
			else
			PitchIntercept =  ANGLES_340Deg;
			AutoCalcPitch();
			SimpleMoveToRoll (ai.desiredroll);
			if (!ManoeuvreTimeLeft())
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
	 			SimpleMoveToThrust (100);

			}else
			{
				
			}
			break;
		}

	}
		SetControlSurfaces ();

}
void ACMAirStruc::SimpleDiveforHome ( )
{
	switch (ai.ManStep)
	{
		case PHASE0:
		{
 			SimpleMoveToThrust (100);
			ai.ManStep = PHASE1;
			InterceptandRange (&ai.homebase->World);
			ai.desiredhdg = HdgIntercept; 
			SetManoeuvreTime(1500);
		}
		case PHASE1:
		{
			if (World.Y < FT_1000)
				PitchIntercept = ANGLES_0Deg;
			else
				PitchIntercept = ANGLES_345Deg;
			AutoCalcPitch();
			SWord desroll = FindRequiredRoll(hdg - ai.desiredhdg, CombatReqBankData);
			SimpleMoveToRoll(desroll);

			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}

}

void ACMAirStruc::SimpleClimbforHome ( )
{
	switch (ai.ManStep)
	{
		case PHASE0:
		{
 			SimpleMoveToThrust (100);
			ai.ManStep = PHASE1;
			InterceptandRange (&ai.homebase->World);
			ai.desiredhdg = HdgIntercept; 
			SetManoeuvreTime(1500);
		}
		case PHASE1:
		{
			if(vel_ < classtype->bestclimbvel)
				PitchIntercept = ANGLES_0Deg;
			else
				PitchIntercept = ANGLES_15Deg;
			AutoCalcPitch();
			SWord desroll = FindRequiredRoll(hdg - ai.desiredhdg, CombatReqBankData);
			SimpleMoveToRoll(desroll);

			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}

}

void ACMAirStruc::SimpleStraightDive ( )

{
	SWord 	deltaroll;
	UWord	deltaroll_pos;
	SWord	deltaroll_sign;
	
	switch (ai.ManStep)
	{
		case PHASE0:
		{
			SetManoeuvreTime (2000);
 			SimpleMoveToThrust (90);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			SimpleMoveToRoll (ANGLES_0Deg);
			PitchIntercept =  ANGLES_340Deg;
			AutoCalcPitch();
			if (World.Y < FT_1000)
				ai.manoeuvre = MANOEUVRE_SELECT;
			if  (!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;

			break;
		}
	}

}

void ACMAirStruc::SimpleStandOnTail ( )

{
	COORDS3D	target;
	SLong		time;
	AirStrucPtr	unfriendly = *ai.unfriendly;
	
	switch (ai.ManStep)
	{
		case PHASE0:
		{
 			SimpleMoveToThrust (100);
			SetManoeuvreTime (800);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			target.X = ai.unfriendly->World.X;
			target.Y = ai.unfriendly->World.Y;
			target.Z = ai.unfriendly->World.Z;
			InterceptandRange (&target);

			time = (10000 * Range) / MUZZELVEL;
			target.X = ai.unfriendly->World.X + (unfriendly->vel_x * time ) / 10000;
			target.Y = ai.unfriendly->World.Y + (unfriendly->vel_y * time ) / 10000;
			target.Z = ai.unfriendly->World.Z + (unfriendly->vel_z * time ) / 10000;
			InterceptandRange (&target);


			SimpleMoveToHdg (HdgIntercept);
			if (vel_ < MPH55)
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
			}else
			{
				if ((SWord) fly.cpitch < (SWord) PitchIntercept)
				{
					AutoCalcPitch();
				}else
				{
					AutoCalcPitch();
					FireABullet(100);
				}
			}
			if (!ManoeuvreTimeLeft())
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
			break;
		}

	}
}
void ACMAirStruc::SimpleShootToFrighten ( )

{
	AirStrucPtr	unfriendly = *ai.unfriendly;
	
	switch (ai.ManStep)
	{
		case PHASE0:
		{
 			SimpleMoveToThrust (100);
			SetManoeuvreTime (200);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			if (!ManoeuvreTimeLeft())
			{
			   	ai.ManStep = PHASE0;
				ai.manoeuvre=MANOEUVRE_TURNINGFIGHT;
			}
			SimpleTightTurn (FT_1000);
			FireABullet(100);
			break;
		}
	}
}

void ACMAirStruc::SimpleGoHome ( )

{
	
	SLong	temp_range;

	temp_range = Range; 	
	switch (ai.ManStep)
	{
		case PHASE0:
		{
 			SimpleMoveToThrust (100);
			SetManoeuvreTime (1000);
			ai.ManStep = PHASE1;
			InterceptandRange (&ai.homebase->World);
			ai.desiredhdg = HdgIntercept; 
			Range = temp_range;
			if	(		TargetOnSubjectTail(ANGLES_10Deg)
					&&	(Range < 4 * WEAPONSRANGE)
					&&	(ai.combatskill >= SKILL_REGULAR)
				)
				ai.desiredhdg = HdgIntercept + ANGLES_20Deg; 
		}
		case PHASE1:
		{
			if (!ManoeuvreTimeLeft())
			{
				SetManoeuvreTime (500);
				ai.ManStep = PHASE2;
				InterceptandRange (&ai.homebase->World);
				ai.desiredhdg = HdgIntercept; 
				Range = temp_range;
				if	(		TargetOnSubjectTail(ANGLES_10Deg)
						&&	(Range < 4 * WEAPONSRANGE)
						&&	(ai.combatskill >= SKILL_REGULAR)
					)
					ai.desiredhdg = HdgIntercept + ANGLES_340Deg; 
			}
			if (Range < WEAPONSRANGE)
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
			PitchIntercept =  ANGLES_0Deg;
			AutoCalcPitch();
			SimpleMoveToHdg (ai.desiredhdg);
			if (Range > COMBATRANGE +METRES1400)
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
			break;
		}
		case PHASE2:
		{
			if (!ManoeuvreTimeLeft())
			{
				ai.ManStep = PHASE1;
				SetManoeuvreTime (500);
				InterceptandRange (&ai.homebase->World);


				ai.desiredhdg = HdgIntercept; 
				Range = temp_range;
				if	(		TargetOnSubjectTail(ANGLES_10Deg)
						&&	(Range < 4 * WEAPONSRANGE)
						&&	(ai.combatskill >= SKILL_REGULAR)
					)
					ai.desiredhdg = HdgIntercept + ANGLES_20Deg; 
			}
			if (Range < WEAPONSRANGE)
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
			PitchIntercept =  ANGLES_0Deg;
			AutoCalcPitch();
			SimpleMoveToHdg (ai.desiredhdg);
			if (Range > COMBATRANGE+METRES1400)
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
			break;
		}
	}
}
void ACMAirStruc::SimpleMoveAway ( )
{
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			SimpleMoveToThrust(100);
			SetManoeuvreTime(500);
			ai.ManStep = PHASE1;
		}

		case PHASE1:
		{
			PitchIntercept = ANGLES_345Deg;
			AutoCalcPitch();
			SimpleMoveToHdg(HdgIntercept + ANGLES_180Deg);
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}

}

void ACMAirStruc::SimpleAccidentalSpinOut ( )

{
	SimpleSpinOut ( );
}
	
void ACMAirStruc::SimpleLowGYoYo ( )

{
	UWord	dhdg_pos;
	SWord	dhdg_sign;
	SWord dhdg;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			SetManoeuvreTime (1000);
 			SimpleMoveToThrust (100);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			dhdg = (SWord) (hdg - HdgIntercept);
			Math_Lib.Pos (dhdg,dhdg_pos,dhdg_sign);
			if (dhdg_pos < ANGLES_45Deg)
			{
				dhdg_pos = 5*dhdg_pos/4;  
			}
			dhdg = Math_Lib.UseSign ((SWord)dhdg_pos,dhdg_sign);

		 	ai.desiredroll = (Angles) FindRequiredRoll (dhdg,CombatReqBankData);
			SimpleMoveToRoll (ai.desiredroll);
			if (	(SimpleMoveToDesiredPitch (ANGLES_340Deg,ANGLES_15Deg))
				||	(!ManoeuvreTimeLeft())
				)
			{
				ai.ManStep = PHASE2;
				SetManoeuvreTime (500);

			}
			break;
		}
		case PHASE2:
		{
			dhdg = (SWord) (hdg - HdgIntercept);
			Math_Lib.Pos (dhdg,dhdg_pos,dhdg_sign);
			if (dhdg_pos < ANGLES_45Deg)
			{
				dhdg_pos = 5*dhdg_pos/4;  
			}
			dhdg = Math_Lib.UseSign ((SWord)dhdg_pos,dhdg_sign);

		 	ai.desiredroll = (Angles) FindRequiredRoll (dhdg,CombatReqBankData);
			SimpleMoveToRoll (ai.desiredroll);
			if (!ManoeuvreTimeLeft())
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
			break;
		}
	}


}
void ACMAirStruc::SimpleVerticalLoop ( )

{

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			SetManoeuvreTime (1000);
 			SimpleMoveToThrust (100);
			ai.desiredroll = - (ANGLES)ANGLES_45Deg +
 						(Angles)(ANGLES_90Deg * Math_Lib.rnd(2)); 
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			SimpleTightClimbingTurn (ANGLES_7Deg);
			if  (!ManoeuvreTimeLeft())
			{
 				ai.manoeuvre = MANOEUVRE_SELECT;

			}
			break;
		}
	}
}

void ACMAirStruc::SimpleImmelmannTurn ( )
{
	switch(ai.ManStep)
	{
		case PHASE0:
		{
 			SimpleMoveToThrust (100);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			SimpleMoveToRoll(ANGLES_0Deg);
			PitchIntercept = ANGLES_90Deg;
			if(AutoCalcPitch())
			{
				roll += ANGLES_180Deg;
				hdg  += ANGLES_180Deg;
				ai.ManStep = PHASE2;
			}
			break;
		}
		case PHASE2:
		{
			SimpleMoveToRoll(ANGLES_180Deg);
			SWord deltahdg = HdgIntercept - hdg;
			if(deltahdg > 0)
			{
				hdg += (classtype->maxrollrate * Timer_Code.FRAMETIME) / 100;
				deltahdg = HdgIntercept - hdg;
				if(deltahdg < 0)
					ai.ManStep = PHASE3;
			}
			else
			{
				hdg -= (classtype->maxrollrate * Timer_Code.FRAMETIME) / 100;
				deltahdg = HdgIntercept - hdg;
				if(deltahdg > 0)
					ai.ManStep = PHASE3;
			}
			break;
		}
		case PHASE3:
		{
			PitchIntercept = ANGLES_0Deg;
			AutoCalcPitch();
			if(SWord(pitch) < ANGLES_45Deg)
			{
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
				ai.ManStep = 0;
			}
			break;
		}
	}
}

void ACMAirStruc::SimpleHeadOnOffset ( )

{
	SimpleTurningFight();
	return;

}

void ACMAirStruc::SimpleStayWithPrey ( )

{
	
	SWord	acroll_sign,reqroll;
	SWord	deltapitch;
	UWord	acroll_pos;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
 			SimpleMoveToThrust (100);
			SetManoeuvreTime (1500);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			if  (		(!ManoeuvreTimeLeft())
					||	(World.Y < FT_700)
				)
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
			SimpleTightTurn (FT_500);


		}
	}


}
void ACMAirStruc::SimpleGainHeight ( )

{
	
	AirStrucPtr		unfriendly;	
	SWord 	deltaroll;
	UWord	deltaroll_pos;
	SWord	deltaroll_sign,desiredaoa;
	
	switch (ai.ManStep)
	{
		case PHASE0:
		{
			unfriendly = *ai.unfriendly;
			if (	(unfriendly->ai.attacker == this)
				||	(World.Y > classtype->fightceiling)
				)
			{
				ai.manoeuvre=MANOEUVRE_TURNINGFIGHT;
				SimpleTurningFight();
				break;
			}
			SetManoeuvreTime (2000);
 			SimpleMoveToThrust (100);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			PitchIntercept = ANGLES_10Deg;
			AutoCalcPitch();

			InterceptandRange(ai.unfriendly);
			SWord reqdeltahdg = HdgIntercept - hdg;
			if(reqdeltahdg > 0)
				SimpleMoveToRoll(ANGLES_30Deg);
			else
				SimpleMoveToRoll(ANGLES_330Deg);

			if (!ManoeuvreTimeLeft())
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
			break;

		}

	}

}

void	ACMAirStruc::SimpleSplitS ()

{
	SWord 	deltaroll;
	UWord	deltaroll_pos;
	SWord	deltaroll_sign;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			int groundlevel = Land_Scape.GetGroundLevel(this);
			if(World.Y - groundlevel < 150000)
			{
				if(Math_Lib.rnd(1))
					ai.manoeuvre = MANOEUVRE_SCISSORS;
				else
 					ai.manoeuvre = MANOEUVRE_BREAKTURN;
				SetManoeuvreTime(0);
			}
			else
			{
				ai.desiredroll = ANGLES_180Deg;
 				SimpleMoveToThrust (100);
				ai.ManStep = PHASE1;
				if((this != Persons2::PlayerSeenAC) && (this != Persons2::PlayerGhostAC))
					fly.elevator = 0;
			}
		}
		case PHASE1:
		{
			deltaroll = (SWord) (ai.desiredroll - roll);
			SimpleMoveToRoll (ai.desiredroll);
			Math_Lib.Pos (deltaroll,deltaroll_pos,deltaroll_sign);
			if (deltaroll_pos <ANGLES_10Deg)
			{
				ai.ManStep = PHASE2;
	 			SimpleMoveToThrust (0);
				SetManoeuvreTime (1500);

			}
			break;
		}

		case PHASE2:
		{

			PitchIntercept = ANGLES_280Deg;
			AutoCalcPitch();
			if ( 		(!ManoeuvreTimeLeft())
					|| (    DesiredPitchChk (ANGLES_270Deg,ANGLES_20Deg)
						)
				)
			{
	 			SimpleMoveToThrust (100);
				ai.manoeuvre = MANOEUVRE_SELECT;
			}


			break;
		}


	}

}

void	ACMAirStruc::SimpleZoomandDrop ()

{
	SWord phase;
	SWord deltaroll = 0;
	UWord	deltaroll_pos;
	SWord	deltaroll_sign;

	phase = (SWord) ai.ManStep;
	switch (phase)
	{
		case PHASE0:
		{
			ai.desiredroll = ANGLES_0Deg;
 			SimpleMoveToThrust (0);
			SetManoeuvreTime (500);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			SimpleMoveToRoll (ai.desiredroll);
			Math_Lib.Pos (deltaroll,deltaroll_pos,deltaroll_sign);
			if (deltaroll_pos <ANGLES_20Deg)
			{
				SetManoeuvreTime (500);
				ai.ManStep = PHASE2;
			}
			break;
		}
		case PHASE2:
		{
			PitchIntercept = ANGLES_70Deg;
			AutoCalcPitch();
			if (	(SimpleMoveToDesiredPitch (ANGLES_70Deg,ANGLES_10Deg))
				||	(!ManoeuvreTimeLeft())
				)
			{
				ai.ManStep = PHASE3;
 				SimpleMoveToThrust (100);
			}
		break;
		}

		case PHASE3:
		{
			if (SimpleMoveToDesiredPitch (ANGLES_315Deg,ANGLES_10Deg))
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
			break;
		}


	}

}

void ACMAirStruc::SimpleDiveAndZoom ()
{
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			if((Range > FT_3000) && (World.Y < ai.unfriendly->World.Y + FT_1000))
			{
				ai.manoeuvre = MANOEUVRE_ZOOM;
				break;
			}
			SimpleMoveToThrust(100);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			SWord deltahdg = HdgIntercept - hdg;
			SLong desroll = 5 * SLong(deltahdg);
			MODLIMIT(desroll, ANGLES_75_5Deg);
			SimpleMoveToRoll(desroll);
			if((deltahdg < -ANGLES_45Deg) && (deltahdg > ANGLES_45Deg))
				PitchIntercept = ANGLES_0Deg;
			else
				PitchIntercept = Angles(SWord(PitchIntercept) / 2);
			AutoCalcPitch();
			if(Range < WEAPONSRANGE)
				ai.ManStep = PHASE2;
			break;
		}
		case PHASE2:
		{
			AutoCalcPitch();
			SLong desroll = 5 * SLong(SWord(HdgIntercept - hdg));
			MODLIMIT(desroll, ANGLES_75_5Deg);
			SimpleMoveToRoll(desroll);
			if(Range < WEAPONSRANGE / 5)
			{
				ai.manoeuvre = MANOEUVRE_ZOOM;
				ai.ManStep = PHASE0;
			}
		}
	}

}

void ACMAirStruc::SimpleTightTurn (SLong recovery_alt)
{
}

void ACMAirStruc::SimpleTightTurnSubSub (SWord deltapitch)
{
	SLong	desiredroll; 
	UWord	acroll_pos,aoa_pos,dhdg_pos,desiredroll_pos;
	SWord	acroll_sign,reqroll,aoa_sign,dhdg_sign,desiredroll_sign;
		PitchIntercept = (Angles)deltapitch + fly.cpitch;
		{
			if (	(deltapitch > 0)
				&&	((SWord) fly.cpitch < ANGLES_15Deg)
				)
			{
				AutoCalcPitch();
		
			}else
			{
				if (	(deltapitch <= 0)
					)
				{
					AutoCalcPitch();
				}else
				{
					PitchIntercept = ANGLES_0Deg;
					AutoCalcPitch();
				}
			}
			Math_Lib.Pos ((SWord)ai.desiredroll,desiredroll_pos,desiredroll_sign);
			
			if (	(fly.cpitch > ANGLES_5Deg)
				&& (desiredroll_pos > ANGLES_20Deg)
				&& (deltapitch > 0)
					)
			
			{
				if (fly.cpitch > ANGLES_15Deg)
				{
						desiredroll_pos = ANGLES_20Deg;
				}else
				{
					desiredroll = ANGLES_20Deg +  (desiredroll_pos - ANGLES_20Deg) *
								(ANGLES_15Deg - fly.cpitch) / ANGLES_15Deg;
					desiredroll_pos = (Angles) desiredroll;
				}
				ai.desiredroll = (Angles) Math_Lib.UseSign ((SWord)desiredroll_pos,desiredroll_sign);
			}
			SimpleMoveToRoll (ai.desiredroll);
		}
}

void	ACMAirStruc::SimpleCalcVel ()
{
	FP accel = CalcSimpleAccel();
	vel_ += FP(Timer_Code.FRAMETIME) * accel * 100.0;
	
}

void	ACMAirStruc::SimpleMoveToThrust (SWord thrust)

{
	fly.thrustpercent =  thrust * thrust / 100;;

}

void	ACMAirStruc::SimpleWeldedWingMan()
{
	
	switch (ai.ManStep)
	{
		case PHASE0:
		{
			fly.thrustpercent = ThrustfromFF();
			ai.ManStep = PHASE1;
			SetManoeuvreTime (3000);

		}
		case PHASE1:
		{
			if (WeldedWingSixOK())
			{
				if (		(fly.leadflight)					
						&&	 (fly.leadflight->ai.manoeuvre == MANOEUVRE_TOPCOVER)
					)
						ai.manoeuvre = MANOEUVRE_SELECT;
				else if (!leader)
					ai.manoeuvre = MANOEUVRE_SELECT;
				else
				{
					Bool PullHard = FALSE;
					COORDS3D	target;
					SWord	reqdeltahdg,reqdeltahdg_sign;
					UWord	reqdeltahdg_pos;
					SWord	reqdeltapitch,reqdeltapitch_sign;
					UWord	reqdeltapitch_pos;

					target = leader->World;
					target.Y +=	60 * ai.morale;

					InterceptandRange(&target);


					reqdeltahdg   =	HdgIntercept - hdg;
					reqdeltapitch =	PitchIntercept - pitch;
					Math_Lib.Pos (reqdeltahdg,reqdeltahdg_pos,reqdeltahdg_sign);
					Math_Lib.Pos (reqdeltapitch,reqdeltapitch_pos,reqdeltapitch_sign);
					
					SWord DesRoll	= 0;
					SWord IdealRoll = 0;
					if(reqdeltapitch != 0)
						IdealRoll = Math_Lib.arctan(reqdeltahdg, reqdeltapitch);
					else
					{
						if(reqdeltahdg > 0) IdealRoll += ANGLES_90Deg;
						if(reqdeltahdg < 0) IdealRoll -= ANGLES_90Deg;
					}

					if((reqdeltahdg_pos > ANGLES_10Deg) || (reqdeltapitch_pos > ANGLES_10Deg))
					{
						DesRoll = IdealRoll;
						PullHard = TRUE;
					}
					else
					{
						if((leader->roll > MAXCOMBATROLL) || (-leader->roll > MAXCOMBATROLL))
						{
							DesRoll = IdealRoll;
							PullHard = TRUE;
						}
						else
						{
							DesRoll = leader->roll;
							DesRoll += 4 * reqdeltahdg;
							MODLIMIT(DesRoll, ANGLES_90Deg);
							PullHard = FALSE;
						}
					}
					SimpleMoveToRoll(DesRoll);

					if(PullHard)
					{
						SWord RollError = (SWord)roll - IdealRoll;
						if((RollError < ANGLES_90Deg) && (-RollError < ANGLES_90Deg))
						{
							SWord sin_roll, cos_roll;
							Math_Lib.high_sin_cos(roll, sin_roll, cos_roll);
							FP MaxDeltaPitch = (FP)CalcMaxPitchRate() * (FP)Timer_Code.FRAMETIME / (100.0 * 32768.0);
							FP MaxDeltaYaw   = MaxDeltaPitch * sin_roll;
							MaxDeltaPitch	 = MaxDeltaPitch * cos_roll;

							SWord	maxdeltapitch_sign, maxdeltayaw_sign;
							UWord	maxdeltapitch_pos,  maxdeltayaw_pos;
							Math_Lib.Pos((SWord)MaxDeltaPitch, maxdeltapitch_pos, maxdeltapitch_sign);
							Math_Lib.Pos((SWord)MaxDeltaYaw  , maxdeltayaw_pos,   maxdeltayaw_sign);
							FP factor1 = 1, factor2 = 1;
							if(maxdeltapitch_pos > reqdeltapitch_pos) factor1 = (FP)reqdeltapitch_pos / (FP)maxdeltapitch_pos;
							if(maxdeltayaw_pos   > reqdeltahdg_pos)   factor2 = (FP)reqdeltahdg_pos / (FP)maxdeltayaw_pos;
							if(factor1 > factor2) factor1 = factor2;
							pitch += SWord((FP)MaxDeltaPitch * (FP)factor1);
							hdg   += SWord((FP)MaxDeltaYaw   * (FP)factor1);
						}
						fly.cpitch = pitch;

						hdg -= (Angles) CalcHdg ();
					}
					else
						AutoCalcPitch();

					UWord DesRange = 256 * ai.morale;
					if(DesRange < WEAPONSRANGE) DesRange = WEAPONSRANGE;

					FP DeltaVel = (Range - DesRange) * 25.0;
					MODLIMIT(DeltaVel, 200000);
					SLong DesVel = leader->vel_ + DeltaVel;
					if(vel_ > DesVel)
					{
						fly.thrustpercent = 0;
						if(vel_ > leader->vel_ + 200000) vel_ = leader->vel_ + 200000;
					}
					else
					{
						fly.thrustpercent = 200;
						if(vel_ < leader->vel_ - 200000) vel_ = leader->vel_ - 200000;
					}
					
	#ifdef PRINT_WWM_DATA
	PrintVar(0, 1, "D_Range %.1f ", (FP)(DesRange / 100.0));
	PrintVar(0, 2, "Range   %.1f ", (FP)(Range / 100.0));
	PrintVar(0, 3, "Pitch   %.1f ", (FP)((SWord)pitch / 182.04));
	PrintVar(0, 4, "Pitch_I %.1f ", (FP)((SWord)PitchIntercept / 182.04));
	PrintVar(0, 5, "Headg   %.1f ", (FP)((SWord)hdg / 182.04));
	PrintVar(0, 6, "Headg_I %.1f ", (FP)((SWord)HdgIntercept / 182.04));
	PrintVar(0, 8, "D_Pitch %.1f ", (FP)(reqdeltapitch / 182.04));
	PrintVar(0, 9, "D_Headg %.1f ", (FP)(reqdeltahdg / 182.04));
	PrintVar(0,10, "DesRoll %.1f ", (FP)(DesRoll / 182.04));

	if(PullHard) PrintString(0, 12, "PULL HARD");
	else		 PrintString(0, 12, "         ");

	PrintVar(0,14, "L_Vel   %.1f ", (FP)(leader->vel / 10));
	PrintVar(0,15, "DesVel  %.1f ", (FP)(DesVel / 10));
	PrintVar(0,16, "Vel     %.1f ", (FP)(vel / 10));

	#endif
				}
			}
		}
	}
	
}				
void	ACMAirStruc::SimpleBailOut()
{
	switch (ai.ManStep)
	{
		case PHASE0:
		{
			SimpleMoveToThrust(0);	 
			Trans_Obj.LaunchCanopyEject(this,*mobileitem::currworld);
			AirStrucPtr	unfriendly = *ai.unfriendly;
			unfriendly->SetUnfriendly(NULL);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			SimpleMoveToRoll(ANGLES_180Deg);
			PitchIntercept = ANGLES_0Deg;
			AutoCalcPitch();
			SWord swroll = roll;
			if((swroll > ANGLES_135Deg) || (-swroll > ANGLES_135Deg))
			{
				ai.ManStep = PHASE2;
				SetManoeuvreTime(100);
			}
			break;
		}
		case PHASE2:
#if defined(BOB_LINUX)
		case PHASE3:
		case PHASE4:
#endif
		{
			SimpleMoveToRoll(ANGLES_180Deg);
			PitchIntercept = ANGLES_30Deg;
			AutoCalcPitch();
			if(!TimeLeft())
			{
				Trans_Obj.LaunchParachute(this,this->World,0,*mobileitem::currworld);
#if defined(BOB_LINUX)
				if (!weap.Ejected && !getenv("BOB_NO_BDG_GRUNT"))
				{
					if (ai.ManStep < PHASE4)
					{
						if (!getenv("BOB_TEST_JAMCANOPY"))
							Trans_Obj.LaunchCanopyEject(this,*mobileitem::currworld);
						ai.ManStep = (ai.ManStep == PHASE2) ? PHASE3 : PHASE4;
						SetManoeuvreTime(200);
					}
					else
					{
						ai.manoeuvre = MANOEUVRE_MAKEFORFRIENDLY;
						ai.ManStep = PHASE0;
					}
					if (getenv("BOB_TRACE_BAILOUT"))
						fprintf(stderr, "[bailout] (simple) uid=0x%x could not get out -> %s\n", (unsigned)uniqueID.count,
						        ai.manoeuvre == MANOEUVRE_MAKEFORFRIENDLY ? "gives up, heads for home" : "tries the canopy again");
				}
#endif

				if((nationality == NAT_RAF) && (!PlayerInGroup()) && (!Math_Lib.rnd(20)))
				{
					AirStrucPtr caller = FindBuddy();
					AirStrucPtr callee = FindGroupLeader();
					if((caller) && (callee) && (caller != callee))
					{
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_MAYDAYORBIT, MSG_DESCRIBEFRIEND, caller, *this, callee));
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_MAYDAYACKNOWLEDGE, MSG_EJECTREPLY, callee, *this, caller));
					}
				}
			}
			break;
		}
	}
}

void	ACMAirStruc::SimpleLineAbreast()
{

	if (!leader) 
	{
			ai.ManStep = PHASE0;
			ai.manoeuvre = MANOEUVRE_DIVEANDZOOM;			
	}else
	{
		if (		(Range < WEAPONSRANGE)
				&&	(information)
			)
		{
			FireABullet(100);
		}
		{
			switch (ai.ManStep)
			{
				case PHASE0:
				{
		 			SimpleMoveToThrust (100);
					ai.ManStep = PHASE1;
				}
				case PHASE1:
				{
					if(		(!leader) || (leader->movecode != AUTO_COMBAT) 
						||	(		(Leader()->ai.manoeuvre != MANOEUVRE_DIVEANDZOOM)
								&&	(Leader()->ai.manoeuvre != MANOEUVRE_ZOOM)
								&&	(Leader()->ai.manoeuvre != MANOEUVRE_LINEABREAST)
								&&	(Leader()->ai.manoeuvre != MANOEUVRE_COLLISIONAVOIDANCE)	)	)
					{
						ai.manoeuvre = MANOEUVRE_SELECT;
						ai.firsttactic = TACTIC_NULL;
					}
					else
						SimpleFlyWing(Leader(), ANGLES_90Deg, 128 * (formpos & 0xf0));
				}
			}
		}
	}


}
void	ACMAirStruc::SimpleScatter()
{
}
void	ACMAirStruc::SimplePincer()
{
  	switch (ai.ManStep)
	{
		case PHASE0:
		{
			SimpleMoveToThrust (ThrustfromFF());
			SetManoeuvreTime (2000);
			ai.ManStep = PHASE1;

		}
		case PHASE1:
		{
			AirStrucPtr	unfriendly = *ai.unfriendly;
			SWord	sinbearing,cosbearing;
			SLong	range = METRES1200;
			ANGLES brg;

			brg = (Angles)((SWord)ai.desiredhdg + (SWord)unfriendly->hdg);
			Math_Lib.high_sin_cos(brg,sinbearing,cosbearing);

			despos = unfriendly->World; 			
			despos.X += MULDIVSIN (sinbearing,range,ANGLES_FRACT);
			despos.Z += MULDIVSIN (cosbearing,range,ANGLES_FRACT);
			despos.Y += FT_500;
			InterceptandRange (&despos);

			PitchIntercept = PitchIntercept;
			AutoCalcPitch();
			SimpleMoveToHdg (HdgIntercept);

			if	(	(		(!ManoeuvreTimeLeft())
						&&	(Range < COMBATRANGE)
					)
					||
					(!SubjectFacingTarget(ANGLES_80Deg))
				 )

			{
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
			break;
		}
	}


}
void	ACMAirStruc::SimpleMultiWave()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust (ThrustfromFF());
			SetManoeuvreTime (3000);
			ai.ManStep = PHASE1;
   		}
		case PHASE1:
		{
			PitchIntercept = ANGLES_10Deg;
			AutoCalcPitch();
			SimpleMoveToHdg (HdgIntercept);

			if  (		(!ManoeuvreTimeLeft())
					&&	(Range < ENGAGERANGE)
				)
					ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}


}
void	ACMAirStruc::SimpleLeadPursuit()
{
}
void	ACMAirStruc::SimpleLagPursuit()
{
}

void	ACMAirStruc::SimpleCircumvent()
{
}
void	ACMAirStruc::SimpleRoundAbout()
{
	SimpleTurningFight();
	return;

}
void	ACMAirStruc::SimpleSplitManoeuvre()
{


	switch (ai.ManStep)
	{
		case PHASE0:
		{
			SimpleMoveToThrust (ThrustfromFF());
			SetManoeuvreTime (1500);
			ai.ManStep = PHASE1;

		}
		case PHASE1:
		{
			PitchIntercept = ai.desiredpitch;
			AutoCalcPitch();
			SimpleMoveToHdg (ai.desiredhdg);
			if  (		(ChkAtDesiredHdg (ai.desiredhdg,ANGLES_40Deg))
					||	(!ManoeuvreTimeLeft())
				)
			{
				RndVal	rndnum = Math_Lib.rnd();
				if (		(rndnum > RND50PC)
						&&	(ai.morale < MORALE_MEDIUM)
					)
				{
					ai.ManStep = PHASE0;
					ai.manoeuvre = MANOEUVRE_EXTENSION;
				}else
					ai.manoeuvre = MANOEUVRE_SELECT;
			}

		}
	}


}
void	ACMAirStruc::SimpleHeadOn ( )
{

	AirStrucPtr	unfriendly = *ai.unfriendly;

	SLong temp_range;
	temp_range = Range; 	
	COORDS3D	target;
	SWord c,s;
	SWord newhdg;
	UByte	FF = FlyingFactor();

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			InterceptandRange(ai.unfriendly);
			SimpleMoveToThrust (ThrustfromFF());
			SetManoeuvreTime (2000);
			SWord dhdg = HdgIntercept - hdg;
			if ((dhdg) > 0)
				ai.desiredhdg = ANGLES_90Deg;
			else
				ai.desiredhdg = ANGLES_270Deg;
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			InterceptandRange(ai.unfriendly);
			ANGLES bca = BestClimbAngle();
			if (PitchIntercept > bca) PitchIntercept = bca;
			AutoCalcPitch();

			ANGLES desiredhdg = ai.desiredhdg;
			ANGLES unfHdgIntercept = HdgIntercept;
			SLong	unfRange = Range;
			newhdg = unfriendly->hdg + ai.desiredhdg;

			Math_Lib.high_sin_cos((Angles)newhdg,s,c);
			target.X = unfriendly->World.X + ((METRES30 * s) >> ANGLES_SHIFT);
			target.Y = unfriendly->World.Y;
			target.Z = unfriendly->World.Z + ((METRES30 * c) >> ANGLES_SHIFT);
			InterceptandRange (&target);
			desiredhdg = HdgIntercept;

			SWord	reqdeltahdg = hdg - desiredhdg;
		 	ANGLES reqroll = (Angles)FindRequiredRoll (reqdeltahdg,CombatReqBankData);

			int decisionpoint = Math_Lib.rnd(2);

			if  (		(Range < (2 * BREAKTURNRADIUS ))
					&&	(FF < 200)
				)
			{
				if (decisionpoint)
				{
					if (FF < 90)
					{
						ai.manoeuvre = MANOEUVRE_PANICTURN;
						ai.ManStep = PHASE0;
					}else  
					{
						ai.manoeuvre = MANOEUVRE_BREAKTURN;
						ai.ManStep = PHASE0;
					}
				}else
				{
					ai.ManStep = PHASE2;
				}

			}else if	(		(Range < BREAKTURNRADIUS)
							
						)
			{
				if (decisionpoint)
				{
					ai.manoeuvre = MANOEUVRE_BREAKTURN;
					ai.ManStep = PHASE0;
				}else
				{
					ai.desiredhdg = ai.desiredhdg  + ANGLES_180Deg;
					ai.ManStep = PHASE2;
				}
			}

			if  (!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
		case PHASE2:
		{
			InterceptandRange(ai.unfriendly);
			ANGLES bca = BestClimbAngle();
			if (PitchIntercept > bca ) PitchIntercept = bca;
			AutoCalcPitch();

			ANGLES desiredhdg = ai.desiredhdg;
			ANGLES unfHdgIntercept = HdgIntercept;
			SLong	unfRange = Range;
			newhdg = unfriendly->hdg + ai.desiredhdg;

			Math_Lib.high_sin_cos((Angles)newhdg,s,c);
			target.X = unfriendly->World.X + ((METRES30 * s) >> ANGLES_SHIFT);
			target.Y = unfriendly->World.Y;
			target.Z = unfriendly->World.Z + ((METRES30 * c) >> ANGLES_SHIFT);
			InterceptandRange (&target);
			desiredhdg = HdgIntercept;

			SWord	reqdeltahdg = hdg - ai.desiredhdg;
		 	SWord reqroll = FindRequiredRoll (reqdeltahdg,CombatReqBankData);
			SimpleMoveToRoll((Angles)reqroll);

			if  (!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			if	(SubjectOnTargetTail(ANGLES_80Deg))
			{
				if	(		(ai.unfriendly == Manual_Pilot.ControlledAC2)
						&&	(((AirStruc*)ai.unfriendly)->Follower())
					)
					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_HEADON, MSG_HEADON, ((AirStruc*)ai.unfriendly)->Follower(), *this, ((AirStruc*)ai.unfriendly)));

				int startpoint = Math_Lib.rnd(2);
				ai.ManStep = PHASE0;
				if (FF < 90)
				{
					if (startpoint)
						ai.manoeuvre = MANOEUVRE_JINK;
					else
						ai.manoeuvre = MANOEUVRE_MILDSCISSORS;
				}else if (FF < 200)
				{
					if (startpoint)
							ai.manoeuvre = MANOEUVRE_STRAIGHTANDLEVEL;
					else
							ai.manoeuvre = MANOEUVRE_EXTENSION;
				}else 
				{
					if (startpoint)
							ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
					else
							ai.manoeuvre = MANOEUVRE_BREAKTURN;
				}
			}
		}
	}
	
}
void	ACMAirStruc::SimpleLineAstern()
{
	if (!leader) 
	{
			ai.ManStep = PHASE0;
			ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
			ai.firsttactic = TACTIC_NULL;
	}else
	{
		if (Range < 2 * WEAPONSRANGE)
		{
			ai.manoeuvre = MANOEUVRE_DIVEANDZOOM;
			ai.ManStep = PHASE0;
			ai.firsttactic = TACTIC_NULL;
		}
		else
		{
			switch (ai.ManStep)
			{
				case PHASE0:
				{
					SimpleMoveToThrust (ThrustfromFF());
					ai.ManStep = PHASE1;
				}
				case PHASE1:
				{
					if(		(!leader) || (leader->movecode != AUTO_COMBAT) 
						||	(		(Leader()->ai.manoeuvre != MANOEUVRE_DIVEANDZOOM)
								&&	(Leader()->ai.manoeuvre != MANOEUVRE_LINEASTERN)
								&&	(Leader()->ai.manoeuvre != MANOEUVRE_COLLISIONAVOIDANCE)	)	)
					{
						ai.manoeuvre = MANOEUVRE_SELECT;
						ai.firsttactic = TACTIC_NULL;
					}
					else
						SimpleFlyWing(Leader(), ANGLES_180Deg, 128 * (formpos & 0xf0));

				}
			}
		}
	}
}

void ACMAirStruc::SimpleVicAttack()
{
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			SimpleMoveToThrust(90);
			if(position())
				ai.ManStep = PHASE2;
			else
			{
				ai.ManStep = PHASE1;
				SetManoeuvreTime(250 * formpos);
			}
		}

		case PHASE1:
		{
			PitchIntercept = ANGLES_0Deg;
			AutoCalcPitch();
			SimpleMoveToRoll(ANGLES_0Deg);
			if(!TimeLeft())
				ai.ManStep = PHASE2;
			break;
		}

		case PHASE2:
		{
			if(position() == 0)
			{
				InterceptandRange(ai.unfriendly);
				AutoCalcPitch();
				SWord desroll = FindRequiredRoll (hdg - HdgIntercept, GentleBankData);
				SimpleMoveToRoll(desroll);
			}
			else
			{
				AirStrucPtr lead = FindLeadCandidate();
				if((lead) && (lead->ai.manoeuvre == MANOEUVRE_VICATTACK))
					SimpleFlyWing(lead);
			}
			
			if(Distance3DSquared(&ai.unfriendly->World) < FP(50000) * FP(50000))
			{
				SimpleMoveToThrust(100);
				ai.ManStep = PHASE3;
			}
			break;
		}

		case PHASE3:
		{
			InterceptandRange(ai.unfriendly);
			AutoCalcPitch();
			SWord desroll = FindRequiredRoll (hdg - HdgIntercept, CombatReqBankData);
			SimpleMoveToRoll(desroll);

			if(Range < 5000)
			{
				ai.ManStep = PHASE4;
				SetManoeuvreTime(500);
			}
			break;
		}

		case PHASE4:
		{
			PitchIntercept = ANGLES_315Deg;
			AutoCalcPitch();
			SimpleMoveToRoll(ANGLES_0Deg);
			if(!TimeLeft())
			{
				ai.firsttactic = TACTIC_NULL;
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
			break;
		}
	}
}

void ACMAirStruc::SimpleShootTooEarly()
{
}

void	ACMAirStruc::SimpleLagRoll()
{

}

void	ACMAirStruc::SimpleExtensionManoeuvre()
{

}


void ACMAirStruc::SimpleDivingSpin()
{
	switch(ai.ManStep)
	{
		case 0:
		{
			SimpleMoveToThrust(100);
			ai.ManStep = 1;
			SetManoeuvreTime(1000);
		}
		case 1:
		{
			SWord deltapitch = pitch - ANGLES_345Deg;
			SWord desroll = ANGLES_90Deg - deltapitch;
			if(SWord(roll) < 0)
				desroll *= -1;
			SimpleMoveToRoll(desroll);
			PitchIntercept = ANGLES_345Deg;
			AutoCalcPitch();
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}

void	ACMAirStruc::SimpleReverseTurn()
{
}

void	ACMAirStruc::SimpleSelfAsBait()
{
}
void	ACMAirStruc::SimpleJink()
{
}
void	ACMAirStruc::SimpleBreakTurn()
{
}
void	ACMAirStruc::SimpleLazyTurn()
{
}
void	ACMAirStruc::SimpleBreak180()
{
}

void ACMAirStruc::SimpleBreakLow()
{
 	switch (ai.ManStep)
 	{
 		case PHASE0:
 		{
 			SimpleMoveToThrust(100);
			if(SWord(HdgIntercept - hdg) > 0)
				ai.desiredroll = ANGLES_135Deg;
			else
				ai.desiredroll = ANGLES_225Deg;
			ai.ManStep = PHASE1;
			SetManoeuvreTime(500);
 			break;	
 		}
 		case PHASE1:
 		{	
			SimpleMoveToRoll(ai.desiredroll);
 			PitchIntercept = ANGLES_45Deg;
			PitchIntercept = -PitchIntercept;
			AutoCalcPitch();
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}

void ACMAirStruc::SimpleBreakHigh()
{
 	switch (ai.ManStep)
 	{
 		case PHASE0:
 		{
 			SimpleMoveToThrust(100);
			if(SWord(HdgIntercept - hdg) > 0)
				ai.desiredroll = ANGLES_45Deg;
			else
				ai.desiredroll = ANGLES_315Deg;
			ai.ManStep = PHASE1;
			SetManoeuvreTime(500);
 			break;	
 		}
 		case PHASE1:
 		{	
			SimpleMoveToRoll(ai.desiredroll);
 			PitchIntercept = ANGLES_45Deg;
			AutoCalcPitch();
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}

void	ACMAirStruc::SimpleBreak90()
{
 	switch (ai.ManStep)
 	{
 		case PHASE0:
 		{
 			SimpleMoveToThrust(100);
			if(SWord(HdgIntercept - hdg) > 0)
				ai.desiredroll = ANGLES_90Deg;
			else
				ai.desiredroll = ANGLES_270Deg;
			ai.ManStep = PHASE1;
			SetManoeuvreTime(500);
 			break;	
 		}
 		case PHASE1:
 		{	
			SimpleMoveToRoll(ai.desiredroll);
 			PitchIntercept = ANGLES_0Deg;
			AutoCalcPitch();
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}

}

void	ACMAirStruc::SimpleHiGBarrelRoll()
{
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			SimpleMoveToThrust(0);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			PitchIntercept = ANGLES_0Deg;
			AutoCalcPitch();
			SWord DesRoll = ANGLES_45Deg;	DesRoll = -DesRoll;
			SimpleMoveToRoll(DesRoll);

			if(((SWord)pitch == (SWord)PitchIntercept) && ((SWord)roll == DesRoll))
				ai.ManStep = PHASE2;
		
			break;
		}
		case PHASE2:
		{
			PitchIntercept = ANGLES_45Deg;
			AutoCalcPitch();
			SWord DesRoll = 2 * SWord(pitch);
			SimpleMoveToRoll(DesRoll);

			if(((SWord)pitch == (SWord)PitchIntercept) && ((SWord)roll == DesRoll))
				ai.ManStep = PHASE3;
		
			break;
		}
		case PHASE3:
		{
			PitchIntercept = ANGLES_0Deg;
			AutoCalcPitch();
			SWord DesRoll = ANGLES_180Deg - 2 * SWord(pitch);
			SimpleMoveToRoll(DesRoll);

			SWord dHdg = CalcHdg();
			hdg -= 2 * dHdg;

			if(((SWord)pitch == (SWord)PitchIntercept) && ((SWord)roll == DesRoll))
				ai.ManStep = PHASE4;
		
			break;
		}
		case PHASE4:
		{
			PitchIntercept = ANGLES_45Deg;	PitchIntercept = -PitchIntercept;
			AutoCalcPitch();
			SWord DesRoll =  -2 * SWord(pitch) - ANGLES_180Deg;
			SimpleMoveToRoll(DesRoll);

			SWord dHdg = CalcHdg();
			hdg -= 2 * dHdg;

			if(((SWord)pitch == (SWord)PitchIntercept) && ((SWord)roll == DesRoll))
				ai.ManStep = PHASE5;
		
			break;
		}
		case PHASE5:
		{
			PitchIntercept = ANGLES_0Deg;
			AutoCalcPitch();
			SWord DesRoll =  2 * SWord(pitch);
			SimpleMoveToRoll(DesRoll);

			if(((SWord)pitch == (SWord)PitchIntercept) && ((SWord)roll == DesRoll))
			{
				SimpleMoveToThrust(ThrustfromFF());
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
		
			break;
		}
	}
		
}
void	ACMAirStruc::SimplePanicTurn()
{
}
void	ACMAirStruc::SimpleUnBalancedFlight()
{
}
void	ACMAirStruc::SimpleTrackingShot()
{
}
void	ACMAirStruc::SimpleSnapShot()
{
}
void	ACMAirStruc::SimpleStayOnTail()
{

}

void ACMAirStruc::SimpleHeadOnAttack()
{
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			if(World.Y < ai.unfriendly->World.Y)
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
				ai.firsttactic = TACTIC_NULL;
				return;
			}
			if(formpos == 0)
			{
				AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
				AirStrucPtr target = unf->GetLeadAc();

				if(target != unf)
				{
					SetUnfriendly(target);
				}
			}
			SimpleMoveToThrust(90);
			SetManoeuvreTime(6000);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			if(formpos == 0)
			{
				COORDS3D despos = ai.unfriendly->World;
				Float sin, cos;
				Math_Lib.high_sin_cos(AirStrucPtr(ai.unfriendly)->hdg, sin, cos);
				despos.X += sin * 200000.0;
				despos.Y += 75000;
				despos.Z += cos * 200000.0;
				Range = Distance3D(&despos, &World);
				AirStrucPtr unf = AirStrucPtr(ai.unfriendly);

				FP deltaTX = (10000.0 * FP(despos.X - World.X)) / FP(vel_x - unf->vel_x);
				FP deltaTZ = (10000.0 * FP(despos.Z - World.Z)) / FP(vel_z - unf->vel_z);

				MODMAXMIN(deltaTX, 0, 6000);
				MODMAXMIN(deltaTZ, 0, 6000);

				despos.X += unf->vel_x * (deltaTX + deltaTZ) * 0.5 * 0.0001;
				despos.Z += unf->vel_z * (deltaTX + deltaTZ) * 0.5 * 0.0001;

				InterceptandRange(&despos);
				
				AutoCalcPitch();
				SWord desroll = FindRequiredRoll (hdg - HdgIntercept, GentleBankData);
				SimpleMoveToRoll(desroll);
				if(Range < 5000)
					ai.ManStep = PHASE2;
				break;
			}
			else
			{
				AirStrucPtr lf = FindGroupLeader();
				SetManoeuvreTime(0);
				despos = *PositionWRTLeader(lf);
				despos.X -= (lf->vel_x * Timer_Code.FRAMETIME) / 10000;
				despos.Y -= (lf->vel_y * Timer_Code.FRAMETIME) / 10000;
				despos.Z -= (lf->vel_z * Timer_Code.FRAMETIME) / 10000;

				FP leadrange = 25000;
				despos.X += FP(lf->vel_x) * leadrange / FP(lf->vel_);
				despos.Y += FP(lf->vel_y) * leadrange / FP(lf->vel_);
				despos.Z += FP(lf->vel_z) * leadrange / FP(lf->vel_);
				InterceptandRange(&despos);
				FP desroll = FindRequiredRoll(SWord(hdg) - SWord(HdgIntercept), CombatReqBankData);
				if((Range - leadrange > -5000) && (Range - leadrange < 5000))
					desroll += SWord(lf->roll);
				MODLIMIT(desroll, ANGLES_90Deg);
				SimpleMoveToRoll(desroll);
				AutoCalcPitch();

				FP range	 = FP(despos.X - World.X) * FP(lf->vel_x) + FP((despos.Z - World.Z)) * FP(lf->vel_z);
				range       /= FP(lf->vel_);
				FP desvel	 = lf->vel_ + 10 * (range - leadrange);
				CalcVelAlt(desvel);

				if(lf->ai.ManStep == PHASE2)
				{
					AirStrucPtr leadbomber = AirStrucPtr(lf->ai.unfriendly);
					AirStrucPtr target     = leadbomber;
					for(AirStrucPtr t = leadbomber; t; t = t->Follower())
						if( (t->position()) && ((position() & 0x01) == (t->position() & 0x01)) )
						{
							target = t;
							break;
						}
					
					SetUnfriendly(target);

					ai.ManStep = PHASE2;
				}
				break;
			}
		}
		case PHASE2:
		{
			SimpleMoveToRoll(ANGLES_180Deg);
			SWord swroll = roll;
			hdg -= Angles(CalcHdg());

			if((swroll > ANGLES_170Deg) || (-swroll > ANGLES_170Deg))
				ai.ManStep = PHASE3;
			break;
		}
		case PHASE3:
		{
			PitchIntercept = ANGLES_270Deg;
			AutoCalcPitch();
			hdg -= Angles(CalcHdg());

			if(SWord(pitch) == (ANGLES_270Deg - 65536))
			{
				hdg  += ANGLES_180Deg;
				pitch = Angles(-32767 - SWord(pitch));
				roll += ANGLES_180Deg;
				ai.ManStep = PHASE4;
				SetManoeuvreTime(1000);
			}
			break;
		}
		case PHASE4:
		{
			AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
			COORDS3D targ = unf->World;
			InterceptandRange(ai.unfriendly);
			SWord dhdg   = SWord(hdg)   - SWord(HdgIntercept);
			SWord dpitch = SWord(pitch) - SWord(PitchIntercept);

			SWord swpitch = PitchIntercept;
			SWord deltahdg = unf->hdg - ANGLES_180Deg - HdgIntercept;
			HdgIntercept -= deltahdg;

			SWord swhdg = SWord(hdg) - SWord(HdgIntercept);

			PitchIntercept = Angles(2 * SWord(PitchIntercept));
			AutoCalcPitch();
			SWord desroll = -2.0 * swhdg;
			SimpleMoveToRoll(desroll);
		
			if(Range < 2 * INSIDEWEAPONSRANGE)
			{
				if(dhdg   < 0)	dhdg   *= -1;
				if(dpitch < 0)	dpitch *= -1;
				if(dpitch < dhdg) dpitch = dhdg;
				if((Range < WEAPONSRANGE) && (FP(Range) * FP(dpitch) * 0.0001 < 1000))
					FireABullet(100);

			}

			if(!TimeLeft())
			{
				ai.manoeuvre = MANOEUVRE_SELECT;			
				ai.firsttactic = TACTIC_NULL;
			}

			if(Range < 20000)
			{	
				ai.ManStep = PHASE5;
				SetManoeuvreTime(200);
			}
			break;
		}
		case PHASE5:
		{
			SimpleMoveToRoll(0);
			PitchIntercept = ANGLES_315Deg;
			AutoCalcPitch();
			if(!TimeLeft())
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
				ai.firsttactic = TACTIC_NULL;
			}

			break;
		}
	}
}

void ACMAirStruc::SimpleLufberry()
{
	if((!leader) && (!follower))
	{
		ai.manoeuvre = MANOEUVRE_SELECT;
		return;
	}

	ACMMODEL& ACM = *fly.pAcmModel;
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			SetManoeuvreTime(3000);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			SWord no_ac = 0;
			FP x = 0;
			FP y = 0;
			FP z = 0;
			for(AirStrucPtr ac = FindGroupLeader(); ac; ac = ac->fly.nextflight)
				for(AirStrucPtr f = ac; f; f = f->Follower())
				{
					no_ac++;
					x += f->World.X;
					y += f->World.Y;
					z += f->World.Z;
				}

			x /= no_ac;
			y /= no_ac;
			z /= no_ac;

			COORDS3D targ;
			targ.X = x;
			targ.Y = y;
			targ.Z = z;

			AirStrucPtr target = NULL;
			if(formpos == 0)
			{
				for(AirStrucPtr nf = this; nf; nf = nf->fly.nextflight)
					if(nf->fly.nextflight == NULL)
						for(AirStrucPtr f = nf; f; f = f->Follower())
							target = f;
			}
			else
			{
				AirStrucPtr leadac = FindGroupLeader();

				for(AirStrucPtr nf = leadac; nf; nf = nf->fly.nextflight)
				{
					if(nf->fly.nextflight == this)
						for(AirStrucPtr f = nf; f; f = f->Follower())
							target = f;
					else
						for(AirStrucPtr f = nf; f; f = f->Follower())
							if(f->follower == this)
								target = f;
				}
			}
			

			InterceptandRange(&targ);
			FP desrange = 4400 * no_ac;
			FP rangesq = Distance3DSquared(&(target->World));
			FP desvel;
			if(rangesq > (50000.0 * 50000.0))
				fly.thrustpercent = 100;
			else
				fly.thrustpercent = 50;

			SWord deshdg;
			if(Range > 3 * desrange)
				deshdg = HdgIntercept;
			else
				deshdg = HdgIntercept + ANGLES_90Deg * (3 - Range / desrange) * 0.5;

			SWord deltahdg = SWord(hdg) - SWord(deshdg);
			SWord desroll = FindRequiredRoll(deltahdg, CombatReqBankData);
			SimpleMoveToRoll(desroll);
			PitchIntercept = Angles(SWord(PitchIntercept) / 2);
			AutoCalcPitch();
			
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}
}

void ACMAirStruc::SimpleSteepDive()
{
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			SetManoeuvreTime(1000);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			SWord swroll = roll;
			if((swroll < ANGLES_90Deg) && (-swroll < ANGLES_90Deg))
				SimpleMoveToRoll(ANGLES_0Deg);
			else
				SimpleMoveToRoll(ANGLES_180Deg);
			
			PitchIntercept = Angles(SWord(ANGLES_300Deg));

			AutoCalcPitch();

			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}
}

void ACMAirStruc::SimpleUpAndUnder()
{
	if(ai.unfriendly == NULL)
	{
		ai.manoeuvre = MANOEUVRE_SELECT;
		return;
	}

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			ai.ManStep = PHASE1;
			SetManoeuvreTime(3000);
		}
		case PHASE1:
		{
			const Float desrange = 30000;
			const Float deltaalt = 10000;

			AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
			COORDS3D target = unf->World;
			Float sin, cos;
			Math_Lib.high_sin_cos(unf->hdg, sin, cos);
			target.X -= desrange * sin;
			target.Y -= deltaalt;
			target.Z -= desrange * cos;
			InterceptandRange(&target);
			AutoCalcPitch();
		
			SWord reqroll = FindRequiredRoll(hdg - HdgIntercept, CombatReqBankData);
			SimpleMoveToRoll(reqroll);

			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;

			if(Range < 1000)
			{
				ai.ManStep = PHASE2;
				SetManoeuvreTime(3000);
			}
			break;
		}
		case PHASE2:
		{
			COORDS3D target = ai.unfriendly->World;
			SLong dx, dy, dz;
			CalcLead(this, AirStrucPtr(ai.unfriendly), dx, dy, dz, FALSE);
			target.X += dx;
			target.Y += dy;
			target.Z += dz;

			InterceptandRange(&target);
			AutoCalcPitch();

			SWord reqroll = FindRequiredRoll(hdg - HdgIntercept, CombatReqBankData);
			SimpleMoveToRoll(reqroll);

			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;

			if(Range < 20000)
			{
				ai.manoeuvre=MANOEUVRE_TURNINGFIGHT;
				ai.ManStep = PHASE0;
				SetManoeuvreTime(1500);
			}
			break;
		}
	}
}

void ACMAirStruc::SimpleStallTurn()
{
	switch(ai.ManStep)
	{
		case 0:
		{
			SimpleMoveToThrust(0);
			ai.ManStep = 1;
			SetManoeuvreTime(2000);
		}
		case 1:
		{
			PitchIntercept = ANGLES_60Deg;
			AutoCalcPitch();
			SimpleMoveToRoll(ANGLES_0Deg);
			if(vel_ < classtype->minvel / 2)
			{
				ai.ManStep = 2;
				if(SWord(HdgIntercept - hdg) > 0)
					ai.desiredroll = ANGLES_45Deg;
				else
					ai.desiredroll = ANGLES_315Deg;
				ai.desiredhdg = HdgIntercept;
			}
			break;
		}
		case 2:
		{
			SWord desroll = 0;
			if(SWord(pitch) > 0)
				desroll = ai.desiredroll;
			if(SWord(roll) < desroll)
				roll += (ANGLES_45Deg * Timer_Code.FRAMETIME) / 200;
			else
				roll -= (ANGLES_45Deg * Timer_Code.FRAMETIME) / 200;
			SWord deltaang = (ANGLES_30Deg * Timer_Code.FRAMETIME) / 100;
			pitch -= deltaang;
			hdg += (2 * SWord(roll) * Timer_Code.FRAMETIME) / 100;
			if(SWord(pitch) < SWord(ANGLES_315Deg))
			{
				ai.ManStep = 3;
				SimpleMoveToThrust(100);
			}
			break;
		}
		case 3:
		{
			AutoCalcPitch();
			SWord reqroll = FindRequiredRoll(hdg - HdgIntercept, CombatReqBankData);
			SimpleMoveToRoll(reqroll);
			if(vel_ > classtype->minvel)
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}

void ACMAirStruc::SimpleSlashingAttack()
{
	if(ai.unfriendly == NULL)
	{
		ai.manoeuvre = MANOEUVRE_SELECT;
		return;
	}

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			fly.thrustpercent = 100;
			SetManoeuvreTime(1000);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			InterceptandRange(ai.unfriendly);
			AutoCalcPitch();

			SWord reqroll = FindRequiredRoll(hdg - HdgIntercept, CombatReqBankData);
			SimpleMoveToRoll(reqroll);

			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;

			if(Range < WEAPONSRANGE)
			{
				SWord deltahdg   = SWord(hdg)   - SWord(HdgIntercept);
				SWord deltapitch = SWord(pitch) - SWord(PitchIntercept);
				if(deltahdg   < 0)	deltahdg   *= -1;
				if(deltapitch < 0)	deltapitch *= -1;
				if((deltahdg < ANGLES_30Deg) && (deltapitch < ANGLES_30Deg))
				{
					ai.ManStep = PHASE2;
					SetManoeuvreTime(2000);
				}
			}
			break;
		}
		case PHASE2:
		{
			COORDS3D target = ai.unfriendly->World;
			SLong	 dx, dy, dz;
			CalcLead(this, AirStrucPtr(ai.unfriendly), dx, dy, dz, FALSE);
			target.X += dx;
			target.Y += dy;
			target.Z += dz;
			InterceptandRange(&target);

			SWord deshdg = ANGLES_30Deg;
			deshdg *= (55000.0 - FP(Range)) / 30000.0;
			if(SWord(roll) < 0)
				deshdg *= -1;
			deshdg += HdgIntercept;
			
			SWord deltahdg = deshdg - SWord(hdg);
			SWord desroll = ANGLES_60Deg;
			
			if(deltahdg < 0)
			{
				desroll  *= -1;
				deltahdg *= -1;
			}
			AutoCalcPitch();

			SimpleMoveToRoll(desroll);

			if((!TimeLeft()) || (Range < 10000))
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}
}

void ACMAirStruc::SimpleClimbTurn()
{
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			SimpleMoveToThrust(100);
			SetManoeuvreTime(2000);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			PitchIntercept = ANGLES_30Deg;
			AutoCalcPitch();
			SWord desroll = ANGLES_45Deg;
			if(SWord(roll) < ANGLES_0Deg)
				desroll *= -1;
			SimpleMoveToRoll(desroll);
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}
}

void ACMAirStruc::SimpleRoll360()
{
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			SimpleMoveToThrust(100);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			PitchIntercept = ANGLES_30Deg;
			AutoCalcPitch();
			SimpleMoveToRoll(ANGLES_0Deg);
			hdg -= (Angles) CalcHdg ();

			SWord swroll  = roll;
			SWord swpitch = pitch;
			if((swroll < ANGLES_5Deg) && (-swroll < ANGLES_5Deg) && (swpitch > ANGLES_25Deg) && (swpitch < ANGLES_35Deg))
			{				
				ai.ManStep = PHASE2;
				SetManoeuvreTime(1000);
			}
			break;
		}
		case PHASE2:
		{
			PitchIntercept = ANGLES_30Deg;
			AutoCalcPitch();
			FP desroll = TimeLeft();
			if(!desroll)
				ai.manoeuvre = MANOEUVRE_SELECT;
			desroll *= 65.536;
			SimpleMoveToRoll(SWord(desroll));
			hdg -= (Angles) CalcHdg ();
			break;
		}
	}
}

void ACMAirStruc::SimpleStraffe()
{
	if((ai.unfriendly != NULL) && (ai.unfriendly->Status.size == AIRSTRUCSIZE) && ((AirStrucPtr(ai.unfriendly))->vel_ < 100000))
	{
	}
	else
	{
		ai.manoeuvre = MANOEUVRE_SELECT;
		return;
	}

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			SimpleMoveToThrust(100);
			SetManoeuvreTime(1000);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			COORDS3D target = ai.unfriendly->World;
			InterceptandRange(&target);
			SWord deltahdg = SWord(HdgIntercept - hdg);
			SLong reqroll = 10 * deltahdg;
			MODLIMIT(reqroll, ANGLES_75_5Deg);
			if(Range < 75000)
			{
				reqroll = 0;
				ai.ManStep = 3;
				SetManoeuvreTime(2000);
			}
			SimpleMoveToRoll(reqroll);
			PitchIntercept = ANGLES_0Deg;
			AutoCalcPitch();

			if( ((deltahdg < ANGLES_10Deg) && (-deltahdg < ANGLES_10Deg)) && (Range < 500000))
				ai.ManStep = PHASE2;

			break;
		}
		case PHASE2:
		{
			InterceptandRange(ai.unfriendly);
			AutoCalcPitch();
			SWord deltahdg   = SWord(HdgIntercept   - hdg) ;
			SWord deltapitch = SWord(PitchIntercept - pitch) ;
			SLong reqroll = 10 * deltahdg;
			MODLIMIT(reqroll, ANGLES_75_5Deg);
			SimpleMoveToRoll(reqroll);

			if(deltahdg   < 0)	deltahdg   *= -1;
			if(deltapitch < 0)	deltapitch *= -1;
			if(deltapitch < deltahdg) deltapitch = deltahdg;
			if((Range < WEAPONSRANGE) && (FP(Range) * FP(deltapitch) * 0.0001 < 1000))
				FireABullet(100);

			if(Range < 20000)
			{
				ai.ManStep = PHASE3;
				SetManoeuvreTime(1500);
			}
			break;
		}
		case PHASE3:
		{
			SimpleMoveToRoll(0);
			PitchIntercept = ANGLES_20Deg;
			AutoCalcPitch();
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}
}

void ACMAirStruc::SimplePeelOff()
{
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			SimpleMoveToThrust(100);
			ai.ManStep = PHASE1;
			if(SWord(HdgIntercept - hdg) > 0)
				ai.desiredroll = ANGLES_90Deg;
			else
				ai.desiredroll = ANGLES_270Deg;
			int numac = 0;
			for(AirStrucPtr ld = FindFormpos0(); ld; ld = ld->fly.nextflight)
				for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
					if(ac != this)
					{
						FP dotprod = FP(vel_z) * FP(ac->World.X - World.X) - FP(vel_x) * FP(ac->World.Z - World.Z);
						dotprod /= FP(vel_) * FSqrt(FP(ac->World.X - World.X) * FP(ac->World.X - World.X) + FP(ac->World.Z - World.Z) * FP(ac->World.Z - World.Z));
						if((dotprod > 0) == (ai.desiredroll == ANGLES_90Deg))
							numac++;
					}
			SetManoeuvreTime(50 * numac);
		}
		case PHASE1:
		{
			SimpleMoveToRoll(ANGLES_0Deg);
			PitchIntercept = ANGLES_0Deg;
			AutoCalcPitch();
			if(!TimeLeft())
			{
				ai.ManStep = PHASE2;
				SetManoeuvreTime(100);
				ai.desiredpitch = ANGLES_0Deg;
				InterceptandRange(Persons2::PlayerGhostAC);
				SWord dhdg = HdgIntercept - hdg;
				if(ai.desiredroll < 0)	dhdg = -dhdg;
				if((Range < 2500) && (dhdg > ANGLES_45Deg) && (dhdg < ANGLES_135Deg))
					if(SWord(PitchIntercept) < 0)
						ai.desiredpitch = ANGLES_45Deg;
					else
						ai.desiredpitch = ANGLES_135Deg;
			}
			break;
		}
		case PHASE2:
		{
			SimpleMoveToRoll(ai.desiredroll);
			PitchIntercept = ai.desiredpitch;
			AutoCalcPitch();
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}

void ACMAirStruc::SimpleFlyThroughCloud()
{
	if(ai.ManStep == 0)
	{
		AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
		if(unf)
		{
			FP dt = 1000;
			if(MissManCampSky().CloudLayerCover(&World) > 0)
				dt = 3000;
			Coords3D targ = unf->World;
			targ.X += unf->vel_x * dt / 10000;
			targ.Y += unf->vel_y * dt / 10000;
			targ.Z += unf->vel_z * dt / 10000;
			InterceptandRange(&targ);
			ai.desiredhdg   = HdgIntercept;
			ai.desiredpitch = PitchIntercept;
		}
		else
		{
			ai.desiredpitch = pitch;
			ai.desiredhdg   = hdg;
		}

		SetUnfriendly(NULL);
		SetManoeuvreTime(300);
		ai.ManStep = PHASE1;
	}

	PitchIntercept = ai.desiredpitch;
	AutoCalcPitch();
	SWord reqroll = FindRequiredRoll(hdg - ai.desiredhdg, CombatReqBankData);
	SimpleMoveToRoll(reqroll);
	if(!TimeLeft())
	{
		if((ai.unfriendly) || (ai.ManStep >= 10))
			ai.manoeuvre = MANOEUVRE_SELECT;
		else
		{
			ai.ManStep = SWord(ai.ManStep) + 1;
			SetManoeuvreTime(300);
		}
	}
}

void ACMAirStruc::SimpleRegroup()
{
	if(ai.unfriendly)
		SetUnfriendly(NULL);

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			MoveToThrust(100);
			SetManoeuvreTime(3000);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			AirStrucPtr lead = FindFormpos0();
			despos = lead->World;
			if(despos.Y < fly.pModel->GroundHeight + FT_500)
				despos.Y = fly.pModel->GroundHeight + FT_500;

			InterceptandRange(&despos);

			AutoCalcPitch();
			SWord reqroll = FindRequiredRoll(hdg - HdgIntercept, CombatReqBankData);
			SimpleMoveToRoll(reqroll);

			if(!TimeLeft())
				if(Range < HALFVISIBLERANGE)
				{
					if(!Art_Int.AttackSpareInLeadersGroup(this))
					{
						ai.manoeuvre = MANOEUVRE_DISENGAGED;
						ai.simpleacm = TRUE;
					}
				}
				else
					ai.ManStep = PHASE0;
		}
	}
}

void ACMAirStruc::SimpleDisengaged()
{
	if(ai.unfriendly)
		SetUnfriendly(NULL);

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			MoveToThrust(90);
			SetManoeuvreTime(1000);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			AirStrucPtr lead = NULL;
			for(AirStrucPtr ld = FindFormpos0(); (ld) && (!lead); ld = ld->fly.nextflight)
				for(AirStrucPtr ac = ld; (ac) && (!lead); ac = ac->Follower())
					if((ac != this) && (ac->World.Y > fly.pModel->GroundHeight + FT_500))
						lead = ac;

			if(!lead)
				manoeuvretime = 0;
			else
			{
#if BOB_LINUX
				static int s_no = -1; if (s_no < 0) s_no = getenv("BOB_NO_PURSUIT_SPREAD") ? 1 : 0;
				const FP vh = FSqrt(FP(lead->vel_x) * FP(lead->vel_x) + FP(lead->vel_z) * FP(lead->vel_z));
				if (!s_no && vh > 1.0)
				{
					const ULong h = ULong(uniqueID.count) * 2654435761u;
					const FP side = ((h >> 11) & 1 ? 1.0 : -1.0) * (8000.0 + FP((h >> 3) & 0xff) / 255.0 * 12000.0);
					const FP ux = FP(lead->vel_x) / vh, uz = FP(lead->vel_z) / vh;
					COORDS3D slot = lead->World;
					slot.X = FP(slot.X) - 10000.0 * ux + side * -uz;
					slot.Z = FP(slot.Z) - 10000.0 * uz + side *  ux;
					InterceptandRange(&slot);
				}
				else
#endif
				InterceptandRange(lead);
				SWord pi = PitchIntercept;
				MODLIMIT(pi, ANGLES_10Deg);
				PitchIntercept = Angles(pi);
				AutoCalcPitch();
				SWord reqroll = FindRequiredRoll(hdg - HdgIntercept, CombatReqBankData);
				MODLIMIT(reqroll, ANGLES_60Deg);
				SimpleMoveToRoll(reqroll);
			}
			
			if(!TimeLeft())
			{
				ai.ManStep = PHASE0;
				if(!formpos)
				{
					if(GroupShouldGoHome(0.5))
					{
						if(follower)
							_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_ALLGOHOME, MSG_DISENGAGE_DELAY_LP_RPT, this, NULL, Follower()));
						else if(fly.nextflight)
							_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_ALLGOHOME, MSG_DISENGAGE_DELAY_LP_RPT, this, NULL, fly.nextflight));

						SetUnfriendly(NULL);
						fly.leadflight = NULL;
						for(AirStrucPtr ld = this; ld; ld = ld->fly.nextflight)
							for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
							{
								ac->waypoint = ac->waypoint->FindWP(WPNAME_EscDisperse);
								if((ac->movecode != AUTO_COMBAT) || (!ac->ai.unfriendly))
								{
									ac->movecode = AUTO_FOLLOWWP;
									ac->information = IF_OUT_POS;
									ac->manoeuvretime = 0;
									ac->ai.manoeuvre = MANOEUVRE_SCREWYOUGUYSIMGOINGHOME;
								}
							}
					}
					else
						if(!Art_Int.AttackSpareInLeadersGroup(this))
						{
							if(follower)
								_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_REGROUP, MSG_DISENGAGE_DELAY_LP_RPT, this, NULL, Follower()));
							else if(fly.nextflight)
								_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_REGROUP, MSG_DISENGAGE_DELAY_LP_RPT, this, NULL, fly.nextflight));

							for(AirStrucPtr ld = this; ld; ld = ld->fly.nextflight)
								for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
								{
									ac->movecode = AUTO_FOLLOWWP;
									ac->information = IF_OUT_POS;
									ac->manoeuvretime = 0;
								}
						}
				}
				else
					if(!ShouldGoHome())
						if(!Art_Int.AttackSpareInLeadersGroup(this))
							if(FindFormpos0()->movecode == AUTO_FOLLOWWP)
							{
								SetUnfriendly(NULL);
								movecode = AUTO_FOLLOWWP;
								information = IF_OUT_POS;
								manoeuvretime = 0;
								waypoint = FindFormpos0()->waypoint;
							}
			}
		}
	}
}

void ACMAirStruc::SimpleImGoingHome()
{
	switch(ai.ManStep)
	{
		case 0:
		{
			if(ai.unfriendly)
				SetUnfriendly(NULL);
			SimpleMoveToThrust(100);
			SetManoeuvreTime(3000);
			ai.ManStep = 1;
		}
		case 1:
		{
			InterceptandRange(&ai.homebase->World);
			SLong desalt = FT_5000;
			if((classtype->visible == ME109) || (classtype->visible == ME110))
				desalt = FT_25000;
			if(World.Y > desalt)
				PitchIntercept = ANGLES_315Deg;
			else
			{
				if(vel_ > classtype->bestclimbvel)
					PitchIntercept = ANGLES_30Deg;
				else
					PitchIntercept = ANGLES_0Deg;
			}
			AutoCalcPitch();
	
			SWord reqroll = FindRequiredRoll(hdg - HdgIntercept, CombatReqBankData);
			MODLIMIT(reqroll, ANGLES_45Deg);
			SimpleMoveToRoll(reqroll);
			if(!TimeLeft())
			{
				movecode = AUTO_FOLLOWWP;
				waypoint = waypoint->FindWP(WPNAME_EscDisperse);
				information = IF_OUT_POS;
				manoeuvretime = 0;
			}
			break;
		}
	}
}

void ACMAirStruc::SimpleCollisionAvoidance()
{
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			MoveToThrust(100);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			PitchIntercept = ai.desiredpitch;
			AutoCalcPitch();
			SWord deltapitch = SWord(PitchIntercept - pitch);
			if(deltapitch < 0) deltapitch *= -1;

			SWord reqroll = FindRequiredRoll(hdg - ai.desiredhdg, CombatReqBankData);
			SWord maxroll = ANGLES_90Deg - 2 * deltapitch;
				MODLIMIT(reqroll, maxroll);
			SimpleMoveToRoll(reqroll);

			if(!TimeLeft())
			{
				if(ShouldGoHome())
					ai.manoeuvre = MANOEUVRE_DISENGAGED;
				else if(ai.firsttactic == TACTIC_DIVEANDZOOM)
					ai.manoeuvre = MANOEUVRE_DIVEANDZOOM;
				else if(ai.firsttactic == TACTIC_HEADONATTACK)
					ai.manoeuvre = MANOEUVRE_HEADONATTACK;
				else if(ai.firsttactic == TACTIC_LINEABREAST)
					ai.manoeuvre = MANOEUVRE_LINEABREAST;
				else if(ai.firsttactic == TACTIC_LINEASTERN)
					ai.manoeuvre = MANOEUVRE_LINEASTERN;
				else if(ai.firsttactic == TACTIC_VICATTACK)
					ai.manoeuvre = MANOEUVRE_VICATTACK;
				else
					ai.manoeuvre = MANOEUVRE_SELECT;
			}
		}
	}
}

void ACMAirStruc::SimpleCollide()
{
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			MoveToThrust(100);
			ai.ManStep = PHASE1;
		}

		case PHASE1:
		{
			AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
			InterceptandRange(unf);

			if(Range < 1000)
				ai.ManStep = PHASE2;

			FP closerate = FP(unf->World.X - World.X) * FP(vel_x - unf->vel_x)
						 + FP(unf->World.Y - World.Y) * FP(vel_y - unf->vel_y)
						 + FP(unf->World.Z - World.Z) * FP(vel_z - unf->vel_z);
			closerate /= Range;

			despos = unf->World;
			if(closerate > 100000)
			{
				FP dt = Range / closerate;
				despos.X += unf->vel_x * dt;
				despos.Y += unf->vel_y * dt;
				despos.Z += unf->vel_z * dt;
				InterceptandRange(&despos);
			}
			SimpleMoveToThrust(100);
			AutoCalcPitch();
			SWord reqroll = FindRequiredRoll(hdg - HdgIntercept, CombatReqBankData);
			SimpleMoveToRoll(reqroll);
			break;
		}

		case PHASE2:
		{
			AircraftAnimData* adptr = (AircraftAnimData*)Anim;
			AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
			AircraftAnimData* unfadptr = (AircraftAnimData*)(unf->Anim);
			InterceptandRange(unf);
			FP closerate = FP(unf->World.X - World.X) * FP(vel_x - unf->vel_x)
						 + FP(unf->World.Y - World.Y) * FP(vel_y - unf->vel_y)
						 + FP(unf->World.Z - World.Z) * FP(vel_z - unf->vel_z);
			closerate /= Range;

			if(closerate > 500000)
			{
				SHAPE.ForceDamage(*this, *unf, &adptr->LEFTWINGIN,  BS_DEAD);
				SHAPE.ForceDamage(*this, *unf, &adptr->RIGHTWINGIN, BS_DEAD);
				SHAPE.ForceDamage(*unf, *this, &unfadptr->LEFTWINGIN,  BS_DEAD);
				SHAPE.ForceDamage(*unf, *this, &unfadptr->RIGHTWINGIN, BS_DEAD);
			}
			else
			{
				SWord dhdg = HdgIntercept - hdg;
				if((dhdg < ANGLES_45Deg) && (-dhdg < ANGLES_45Deg))
				{
					SHAPE.ForceDamage(*this, *unf, &adptr->FRONT,       BS_DEAD);
					SHAPE.ForceDamage(*this, *unf, &adptr->ENGINELEFT,  BS_DEAD);
					SHAPE.ForceDamage(*this, *unf, &adptr->ENGINERIGHT, BS_DEAD);
				}
				else
				{
					if((dhdg > ANGLES_135Deg) || (-dhdg > ANGLES_135Deg))
					{
						SHAPE.ForceDamage(*this, *unf, &adptr->TAIL,     BS_DEAD);
						SHAPE.ForceDamage(*this, *unf, &adptr->FINLEFT,  BS_DEAD);
						SHAPE.ForceDamage(*this, *unf, &adptr->FINRIGHT, BS_DEAD);
					}
					else
					{
						if(dhdg > ANGLES_0Deg)
							SHAPE.ForceDamage(*this, *unf, &adptr->RIGHTWINGIN, BS_DEAD);
						else
							SHAPE.ForceDamage(*this, *unf, &adptr->LEFTWINGIN,  BS_DEAD);
					}
				}

				dhdg = HdgIntercept + ANGLES_180Deg - unf->hdg;
				if((dhdg < ANGLES_45Deg) && (-dhdg < ANGLES_45Deg))
				{
					SHAPE.ForceDamage(*unf, *this, &unfadptr->FRONT,       BS_DEAD);
					SHAPE.ForceDamage(*unf, *this, &unfadptr->ENGINELEFT,  BS_DEAD);
					SHAPE.ForceDamage(*unf, *this, &unfadptr->ENGINERIGHT, BS_DEAD);
				}
				else
				{
					if((dhdg > ANGLES_135Deg) || (-dhdg > ANGLES_135Deg))
					{
						SHAPE.ForceDamage(*unf, *this, &unfadptr->TAIL,     BS_DEAD);
						SHAPE.ForceDamage(*unf, *this, &unfadptr->FINLEFT,  BS_DEAD);
						SHAPE.ForceDamage(*unf, *this, &unfadptr->FINRIGHT, BS_DEAD);
					}
					else
					{
						if(dhdg > ANGLES_0Deg)
							SHAPE.ForceDamage(*unf, *this, &unfadptr->RIGHTWINGIN, BS_DEAD);
						else
							SHAPE.ForceDamage(*unf, *this, &unfadptr->LEFTWINGIN,  BS_DEAD);
					}
				}
			}
			break;
		}
	}
}

Bool ACMAirStruc::SimpleTurnToHdgAndPitch()
{
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			SetManoeuvreTime(1500);
			SimpleMoveToThrust(100);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			AutoCalcPitch();
			SLong reqroll = 5 * SLong(SWord(HdgIntercept - hdg));
			MODLIMIT(reqroll, ANGLES_60Deg);
			SimpleMoveToRoll(reqroll);
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
	return(FALSE);
}

void	ACMAirStruc::SimpleHotSideLagPursuitFight()
{
}

Bool	ACMAirStruc::SimpleSandwichManoeuvres()
{
	return(TRUE);
}
void	ACMAirStruc::SimpleSustainedTurn()
{
}
void	ACMAirStruc::SimpleHighYoYo()
{
}
void	ACMAirStruc::SimpleZoom()
{
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			SetManoeuvreTime(1500);
			SimpleMoveToThrust(100);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			PitchIntercept = ANGLES_45Deg;
			AutoCalcPitch();
			SWord desroll = 0;
			if(ai.unfriendly)
				desroll = SWord(HdgIntercept - hdg);
			MODLIMIT(desroll, ANGLES_45Deg);
			SimpleMoveToRoll(desroll);

			if(		(!TimeLeft())
				||	((ai.unfriendly) && (World.Y > ai.unfriendly->World.Y + FT_1000))
				||	(vel_ < (3 * classtype->minvel) / 2)	)
			{
				if(ShouldGoHome())
				{
					ai.manoeuvre = MANOEUVRE_SELECT;
					ai.firsttactic = TACTIC_NULL;
					return;
				}

				if(ai.firsttactic == TACTIC_LINEABREAST)
 					ai.manoeuvre = MANOEUVRE_LINEABREAST;
 				else if(ai.firsttactic == TACTIC_LINEASTERN)
 					ai.manoeuvre = MANOEUVRE_LINEASTERN;
 				else if(ai.firsttactic == TACTIC_DIVEANDZOOM)
 					ai.manoeuvre = MANOEUVRE_DIVEANDZOOM;
				else
					ai.manoeuvre = MANOEUVRE_SELECT;
			}
		}
	}

}

void	ACMAirStruc::SimpleLowYoYo ( )
{
}	 

void ACMAirStruc::SimpleInterceptHigh()
{
	switch(ai.ManStep)
	{
		case 0:
		{
			SimpleMoveToThrust(100);
			SetManoeuvreTime(1500);
			ai.ManStep = 1;
		}
		case 1:
		{
#if BOB_LINUX
			bdg_pursuit_resteer(this, ACList);
#endif
			SWord dhdg = HdgIntercept - hdg;
			if(dhdg < 0)	dhdg = -dhdg;
			PitchIntercept += Angles(dhdg / 4);

			AutoCalcPitch();

			FP desroll = FindRequiredRoll (hdg - HdgIntercept, CombatReqBankData);
			SimpleMoveToRoll(desroll);

			if(!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}

void ACMAirStruc::SimpleInterceptLow()
{
	switch(ai.ManStep)
	{
		case 0:
		{
			SimpleMoveToThrust(100);
			SetManoeuvreTime(1500);
			ai.ManStep = 1;
		}
		case 1:
		{
#if BOB_LINUX
			bdg_pursuit_resteer(this, ACList);
#endif
			SWord dhdg = HdgIntercept - hdg;
			if(dhdg < 0)	dhdg = -dhdg;
			PitchIntercept -= Angles(dhdg / 4);

			AutoCalcPitch();

			FP desroll = FindRequiredRoll (hdg - HdgIntercept, CombatReqBankData);
			SimpleMoveToRoll(desroll);

			if(!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}

void	ACMAirStruc::SimpleClimbAtSustainedTurnSpeed()
{

}

void	ACMAirStruc::SimpleLowAlt()
{
	switch (ai.ManStep)
	{
		case PHASE0:
		{
			SimpleMoveToThrust (ThrustfromFF());

			SetManoeuvreTime(1000);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			FP despitch = FP(CalcBestClimbPitch()) * FP(vel_) / FP(CalcBestClimbSpeed());
			if((ai.unfriendly) && (TargetFacingSubject(ANGLES_45Deg)))
				despitch *= 0.5;
			PitchIntercept = Angles(SWord(despitch));
			AutoCalcPitch();

			FP desroll = FindRequiredRoll (hdg - HdgIntercept, GentleBankData);
			desroll = desroll * (1000.0 - manoeuvretime) / 1000.0;
			SimpleMoveToRoll(desroll);

			if(!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}

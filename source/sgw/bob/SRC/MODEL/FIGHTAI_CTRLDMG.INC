/* CTRLFAIL-1219 (PO 12-19): the fighter AI flies the plan a pilot with shot-up controls makes (MOVECODE/BOB_CTRLDMG.INC decides:
   run for home, or steer for land before bailing out). Included from FIGHTAI.CPP inside namespace fai, before one_tick.
   The fight laws are tuned for an undamaged aircraft: the attack and defence states pull to the critical angle and hold load
   factors with integral terms scaled to the elevator's full power, and hold the AoA by turning the aircraft directly. With the
   tailplane holed the elevator and the tail's own pitch stiffness both fall (ELMT.CPP: x (1 - TAIL/512)): the same laws then
   hunt. Here the pilot gives up the fight and flies gently: wings level or a shallow bank toward home (bank limit 20-30 deg
   with the aileron authority left, an integral that trims out a wing's lost lift), a flight path held by a load factor between
   0.5 and 1 + e g (e = the elevator authority), the load-factor loop at half the fight laws' integral gain, the stick moved at
   most 0.6 of its travel per second. Fear and panic run on (pma_tick): a panic episode takes the stick as before. */
struct CdPlan { int plan = 0; double tx = 0.0, ty = 0.0; bool started = false; double hT = 600.0, ei = 0.0, ai = 0.0, ec = 0.0; long n = 0;
	int dive = 0, bandit = -1, ndive = 0; double t = 0.0, seenT = -99.0, diveT0 = 0.0, diveH0 = 0.0, bandR = 0.0; };
/* CTRLMERGE-1220 (PO 12-20, "control damage thresholds and the dive: do what is historically accurate"): the damaged fighter's dive.
   History: when attacked, a Bf 109 pilot would "push the stick forward abruptly and bunt into a dive with considerable negative g" (the
   DB 601's fuel injection did not cut; RAE trials of the captured Bf 109E, 1940, Morgan and Smelt, RAeS 1944: "this feature can be used
   with advantage to get out of range"); RAF pilots half-rolled into their dive, as the Merlin's float carburettor cut under negative g
   (Shaw, Fighter Combat, p. 406: "fuel-injected German aircraft often used steep unloaded climbs and dives to escape from carbureted
   Allied fighters"). The RAE also found the 109's elevator so heavy at 400 mph that a pilot "pulling very hard, cannot put on enough
   g to black himself out", and a 109 following a Hurricane's half-roll down low "had insufficient height for recovery": a dive needs
   pitch authority and height. Shaw (p. 182): escape by diving is not available to the slower fighter "unless he can cause his
   opponent to lose sight". So, while he flies his plan (RUN FOR HOME / STEER FOR LAND):
     an enemy fighter (not a bomber or a Stuka) within CD_DIVE_R = 1,000 m, in his sight (the game's line of sight) and behind him with
     its nose on him; elevator authority e >= 0.75 (tail damage <= 128: Rowan's own AircraftDamaged() calls a tail past 127 damaged);
     at least CD_DIVE_START = 1,500 m above the ground and under 80 % of the type's dive limit -> he dives toward home at
     CD_DIVE_DEG = 40 deg, full power: a Luftwaffe pilot pushes over unloaded (down to 0 g), an RAF pilot keeps 0.3 g (no negative g);
   he pulls out (at most 1 + 1.5 e g) when the height left above CD_FLOOR = 600 m AGL is what the pull-out costs at his speed
   (v^2 / (g (n - 1)) x (1 - cos dive angle)), at 85 % of the dive limit, or 8 s after he last saw the bandit (contact broken), and
   levels out there (at least 600 m: room to bail out if the pull fails). No dive: without the pitch authority, below 1,500 m, in a
   panic (the panic model flies him), with under 30 % engine power (the dive was the start of a run home at full power; a glider
   keeps his height for the glide), for a bomber (bombers never get a plan). BOB_CTRLDMG_DIVE=0: no dive (the 12-19 plan). */
static const double CD_DIVE_R = 1000.0, CD_DIVE_E = 0.75, CD_DIVE_START = 1500.0, CD_FLOOR = 600.0, CD_DIVE_DEG = 40.0;
static bool cd_dive_on() { static int on = -1; if (on < 0) { const char* e = getenv("BOB_CTRLDMG_DIVE"); on = (e && e[0] == '0') ? 0 : 1; } return on != 0; }
static int cd_tr() { static int t = -1; if (t < 0) { const char* e = getenv("BOB_TRACE_CTRLDMG"); t = e ? atoi(e) : 0; } return t; }
/* the enemy fighter chasing him: within r, in sight, behind him, nose on him (the nearest) */
static AirStrucPtr cd_pursuer(AirStrucPtr me, double r, double& rr)
{	AirStrucPtr best = 0; rr = 1e9; const V3 mp = pos_of(me); const Body mb = body_of(me);
	for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile)
	{	AirStrucPtr o = AirStrucPtr(m); if (!is_enemy(me, o) || !o->classtype || o->classtype->aerobaticfactor == AEROBATIC_LOW || o->Status.deaded || o->Status.deadtime) continue;
		const V3 ro = sub(mp, pos_of(o)); const double d = len(ro); if (d > r || d >= rr) continue;
		if (to_body(mb, mul(ro, -1.0)).x > 0.0) continue;	/* not behind him */
		if (dot(body_of(o).f, unit(ro)) < 0.7) continue;	/* his nose is not on him */
		if (ma_ai_los(me, o, 0, 0) != 0) continue;	/* out of his sight */
		best = o; rr = d; }
	return best; }
static std::map<int, CdPlan> g_cdp;
static void one_tick(Pilot& p, AirStrucPtr me, double dt);
static bool cd_flying(AirStrucPtr me)	/* a plan to fly, and no panic episode under way */
{	if (g_cdp.empty()) return false;
	std::map<int, CdPlan>::iterator c = g_cdp.find(int(me->uniqueID.count)); if (c == g_cdp.end() || !c->second.plan) return false;
	std::map<int, Pilot>::iterator i = g_p.find(int(me->uniqueID.count)); return i == g_p.end() || i->second.man != M_PANIC; }
static double cd_fac(int b, double div) { return b >= 255 ? 0.0 : 1.0 - double(b) / div; }
static double cd_wrap(double d) { while (d > 180.0) d -= 360.0; while (d < -180.0) d += 360.0; return d; }
static void cd_tick(Pilot& p, AirStrucPtr me, double dt)
{	CdPlan& c = g_cdp[int(me->uniqueID.count)];
	if (p.man == M_PANIC) { one_tick(p, me, dt); return; }	/* a panic episode flies him (the panic model) */
	if (!c.started)
	{	c.started = true; p.stack.clear(); set_man(p, M_NONE); p.tgt = -1; p.fire = false; p.defending = false;
		double h = agl(me); c.hT = h < 400.0 ? 400.0 : h > 3000.0 ? 3000.0 : h; c.ei = p.elevO; c.ec = p.elevO; c.ai = 0.0; }
	p.tick++; c.n++; c.t += dt;
	p.danger -= 0.01; if (p.danger < 0.0) p.danger = 0.0; p.oldDan -= 0.005; if (p.oldDan < 0.0) p.oldDan = 0.0;
	{	AirStrucPtr d = by_id(p.danger_id); p.defending = d && is_enemy(me, d) && p.danger > 1.0 - 0.12 * p.Skill; }	/* he still feels the bandit on him */
	pma_tick(p, me, dt);	/* fear, and the panic test */
	if (p.man == M_PANIC) { pma_panic_fly(p, me, dt); p.mn_time += dt; return; }
	AircraftAnimData* ad = (AircraftAnimData*)me->Anim;
	const double e = cd_fac(ad->TAIL, 512.0), fl = cd_fac(ad->LEFTWINGOUT, 256.0), fr = cd_fac(ad->RIGHTWINGOUT, 256.0), a = fl < fr ? fl : fr;
	/* lateral: a shallow bank toward the target point */
	const V3 P = pos_of(me); const double hdgT = R2D * atan2(c.tx - P.x, c.ty - P.y), err = cd_wrap(hdgT - ed_hdg(me));
	double bmax = 20.0 + 10.0 * fai_max(0.0, fai_min(1.0, (a - 0.5) / 0.25));	/* 30 deg (1.15 g) unless the ailerons are weak: 20 deg at half authority */
	if (c.dive == 2) bmax = 5.0;	/* CTRLMERGE-1220: the pull-out with the wings level (a banked pull-out wastes the lift and the height) */
	const double tb = fai_max(-bmax, fai_min(bmax, 1.0 * err)), bank = bank_deg(me), be = cd_wrap(tb - bank);
	const double rr = 100.0 * R2D * double(me->fly.pModel->RotVel.z);	/* rolling right, deg/s */
	c.ai += 0.01 * be * dt; if (c.ai > 0.4) c.ai = 0.4; if (c.ai < -0.4) c.ai = -0.4;
	p.ail = fai_max(-0.6, fai_min(0.6, 0.03 * be - 0.004 * rr + c.ai)); p.rud = 0.0;
	/* vertical: a gentle flight path by a load-factor hold, detuned */
	const double gam = ed_gam(me), h = agl(me);
	double gamT = fai_max(-3.0, fai_min(3.0, 0.003 * (c.hT - h)));
	double cb = cos(bank / R2D); if (cb < 0.5) cb = 0.5;
	double nmax = 1.0 + (e > 0.0 ? e : 0.3), nmin = 0.5;
	if (cd_dive_on())	/* CTRLMERGE-1220: the dive (above) */
	{	const bool luf = me->nationality == NAT_LUF; const double v = speed(me), vdive = me->classtype->maxdivevel * 1e-4, nP = 1.0 + 1.5 * fai_max(e, 0.0);
		if ((c.n & 7) == 1)
		{	const double rmax = c.dive ? 2.0 * CD_DIVE_R : CD_DIVE_R; double r = 0.0; AirStrucPtr b = cd_pursuer(me, rmax, r);
			if (!b && p.defending)	/* the bandit he knows is on him (fired at, hit: the fighter AI's danger), seen or not just now */
			{	AirStrucPtr d = by_id(p.danger_id); if (d && d->classtype && d->classtype->aerobaticfactor != AEROBATIC_LOW) { const double rd = len(sub(pos_of(me), pos_of(d))); if (rd <= rmax) { b = d; r = rd; } } }
			if (b) { c.bandit = int(b->uniqueID.count); c.seenT = c.t; c.bandR = r; } }
		int pm = 0; float pf = 0.f, pt = 0.f; double pe = 0.0, pa = 0.0;	/* the panic rule: a pilot past his nerve makes no plan, so no dive */
		const bool calm = ::bob_fai_cd_query(me, &pm, &pf, &pt, &pe, &pa) == 0;
		const int eng = 255 - (255 - int(ad->ENGINELEFT)) * (255 - int(ad->FRONT)) / 255; const double pwr = eng >= 254 ? 0.0 : 1.0 - eng / 255.0;	/* (as BOB_CTRLDMG.INC) */
		if (c.dive == 0 && calm && pwr >= 0.3 && c.t - c.seenT < 0.5 && e >= CD_DIVE_E && h >= CD_DIVE_START && (vdive <= 0.0 || v < 0.8 * vdive))
		{	c.dive = 1; c.ndive++; c.diveT0 = c.t; c.diveH0 = h;
			if (cd_tr()) fprintf(stderr, "[ai-ctrl-damage] t=%.2f id=%d DIVE %d toward home: bandit %d at %.0f m behind him, e=%.2f, %.0f m up, %.0f m/s; %s\n", ::bdg_simtime_cs * 0.01, int(me->uniqueID.count),
				c.ndive, c.bandit, c.bandR, e, h, v, luf ? "pushes over (fuel injection: unloaded to 0 g)" : "noses over at 0.3 g (no negative g: the carburettor)"); }
		if (c.dive == 1)
		{	/* the pull-out's cost: the arc at nP (v^2 / (g (nP - 1)) x (1 - cos dive angle)) and 2 s of his sink before the pull bites
			   (rolling the wings level, the stick's travel) */
			const double sg = 1.0 - cos(fai_min(-gam, 90.0) / R2D), loss = v * v / (G0 * fai_max(nP - 1.0, 0.3)) * sg + 2.0 * v * sin(fai_max(-gam, 0.0) / R2D);
			const char* why = h - loss <= CD_FLOOR ? "the height for the pull-out" : (vdive > 0.0 && v >= 0.85 * vdive) ? "the dive limit" : c.t - c.seenT > 8.0 ? "contact broken" : 0;
			if (why) { c.dive = 2; if (cd_tr()) fprintf(stderr, "[ai-ctrl-damage] t=%.2f id=%d PULL OUT (%s): %.0f m up, %.0f m/s, dive %.0f deg, pull-out costs %.0f m at %.1f g\n", ::bdg_simtime_cs * 0.01,
				int(me->uniqueID.count), why, h, v, -gam, loss, nP); } }
		if (c.dive == 1) { gamT = -CD_DIVE_DEG; nmin = luf ? 0.0 : 0.3; nmax = nP; }
		else if (c.dive == 2)
		{	gamT = 0.0; nmax = nP; if (gam < -5.0) nmin = nP;	/* pull at nP until the nose is nearly up */
			if (gam >= -2.0) { c.dive = 0; c.hT = fai_max(h, CD_FLOOR); if (c.hT > 3000.0) c.hT = 3000.0;
				if (cd_tr()) fprintf(stderr, "[ai-ctrl-damage] t=%.2f id=%d LEVEL at %.0f m (dove %.0f m in %.0f s), %.0f m/s; bandit %s\n", ::bdg_simtime_cs * 0.01, int(me->uniqueID.count), h,
					c.diveH0 - h, c.t - c.diveT0, v, c.t - c.seenT > 8.0 ? "lost" : "still in sight"); } } }
	double nT = (cos(gam / R2D) + 0.04 * (gamT - gam)) / cb;
	if (nT > nmax) nT = nmax; if (nT < nmin) nT = nmin;
	const double errn = nT - overload(me), qk = 130.0 / fai_max(ias(me), 60.0), ki = 0.5 * fai_min(0.6, fai_max(0.08, 0.3 * qk * qk));
	c.ei += ki * errn * dt; if (c.ei > 1.0) c.ei = 1.0; if (c.ei < -0.6) c.ei = -0.6;
	const double cmd = fai_max(-1.0, fai_min(1.0, c.ei + 0.01 * errn)), s = 0.6 * dt;
	c.ec = cmd > c.ec + s ? c.ec + s : cmd < c.ec - s ? c.ec - s : cmd;
	p.elev = c.ec;
	p.fire = false; p.brake = false; p.speedMode = 9; p.power = c.dive ? 1.0 : 0.9; p.mn_time += dt;
	if (tr() && (c.n % 33) == 1) fprintf(stderr, "[fai-cd] id=%d plan=%d hdgT=%.0f err=%.0f tb=%.0f bank=%.0f gam=%.1f gamT=%.1f nT=%.2f n=%.2f elev=%.2f ail=%.2f e=%.2f a=%.2f h=%.0f\n",
		int(me->uniqueID.count), c.plan, hdgT, err, tb, bank, gam, gamT, nT, overload(me), p.elev, p.ail, e, a, h); }
}	/* namespace fai */
/* MOVECODE/BOB_CTRLDMG.INC: 1 panicking, 0 calm, -1 the fighter AI does not fly this pilot (BOB_FAI=0 or a bomber) */
bool bob_fai_all();
int bob_fai_cd_query(AirStrucPtr a, int* man, float* fear, float* thr, double* elev, double* ail)
{	using namespace fai;
	*man = -1; *fear = 0.f; *thr = 0.f; *elev = 0.0; *ail = 0.0;
	if (!bob_fai_all() || !a->classtype || a->classtype->aerobaticfactor == AEROBATIC_LOW) return -1;
	std::map<int, Pilot>::iterator i = g_p.find(int(a->uniqueID.count)); if (i == g_p.end()) return 0;
	Pilot& p = i->second; *man = p.man; *elev = p.eOut; *ail = p.ailO;
	static const bool on = pma_sw("BOB_PANIC", true);
	static const double base = getenv("BOB_PANIC_BASE") ? atof(getenv("BOB_PANIC_BASE")) : 100.0, per = getenv("BOB_PANIC_PER") ? atof(getenv("BOB_PANIC_PER")) : 8.0;
	int nv = bdg_nerve(a) / 17; if (nv < 0) nv = 0; if (nv > 15) nv = 15;
	std::map<int, PmaSt>::iterator s = g_pma.find(int(a->uniqueID.count));
	*fear = s != g_pma.end() ? s->second.fear : 0.f; *thr = float(base + per * nv);
	return (p.man == M_PANIC || (on && *fear > *thr)) ? 1 : 0; }
int bob_fai_cd_diving(AirStrucPtr a)
{	using namespace fai;
	if (g_cdp.empty()) return 0; std::map<int, CdPlan>::iterator c = g_cdp.find(int(a->uniqueID.count)); return c == g_cdp.end() || !c->second.plan ? 0 : c->second.dive; }
void bob_fai_cd_set(AirStrucPtr a, int plan, double tx_m, double tz_m)
{	using namespace fai;
	CdPlan& c = g_cdp[int(a->uniqueID.count)];
	if (plan != c.plan) c.started = false;
	c.plan = (plan == 1 || plan == 2) ? plan : 0; c.tx = tx_m; c.ty = tz_m; }
namespace fai {

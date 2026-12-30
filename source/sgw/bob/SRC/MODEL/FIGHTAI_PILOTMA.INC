/* BOB-PILOT-MA-1: the MiG Alley pilot model on the Battle of Britain fighter AI (BOB_FAI=1 pilots only). Included from FIGHTAI.CPP
   inside namespace fai, before one_tick. New code only; the aim/fire code is not touched.
   s1  fear (the inner world: MA-INNER-1 in MiG Alley's MSGAI.CPP) and panic (PILOT-PANIC-1).
   Trace lines carry the prefix [pma_...] and are printed with BOB_TRACE_PMA=1 (counts are kept and printed once a minute too). */
enum { M_PANIC = 140 };
static bool pma_sw(const char* k, bool def) { const char* e = getenv(k); return e ? strcmp(e, "0") != 0 : def; }
static bool pma_trace() { static const int r = getenv("BOB_TRACE_PMA") ? 1 : 0; return r != 0; }
static long g_pmaN[16];	/* trace counters: 0 inner events, 1 panic starts, 2 gtol, 3 seen, 4 learn1, 5 learn2 */

/* s1: fear. Fear is the exiled part of the pilot: a bandit on his tail, a hit, a friend going down, above all losing his own leader
   or wingman. It is relieved by his own kill and by a quiet minute. Self leads (skill) and damps every part, so a hero hardly moves.
   Scale: fear 0..255; a hit adds ~34 to an ace and ~64 to a novice, a lost flight mate ~42 / ~90, 20 s with a bandit on his tail
   ~50 / ~100. A grieving pilot already frightened hands control to the firefighter for 90 s (reckless: no panic), then exhaustion
   and the exiled fear returns. BOB_INNER=0 off. Unlike MA, ai.morale is not written (this game's fighter AI does not read it). */
struct PmaSt
{	int id = -1; bool init = false, primed = false, hit = false; double cs = 0.0; float fear = 0.0f; int kills = 0, friends = 0, mates = 0, ch = 1;
	double ffUntil = 0.0; bool ff = false, l2set = false;	/* the firefighter has the controls until this time */
	int pkind = 0, pside = 1; double panicEnd = -1e9, lastPanic = -1e9; int npanic = 0; };
static std::map<int, PmaSt> g_pma;
static PmaSt& pma_st(AirStrucPtr a) { return g_pma[int(a->uniqueID.count)]; }
static bool pma_dying(AirStrucPtr a)
{	return a->Status.deaded || a->Status.deadtime || a->movecode == AUTO_SPIRAL2GROUND || a->movecode == AUTO_DEATHSEQUENCE; }
static int pma_flight(AirStrucPtr a) { AirStrucPtr l = a->leader ? a->Leader() : a; return l ? int(l->uniqueID.count) : int(a->uniqueID.count); }
/* a bandit on his tail: behind him, inside 1.5 km, nose within 30 deg of him */
static bool pma_on_tail(AirStrucPtr att, AirStrucPtr me)
{	if (!att || att->Status.size != AIRSTRUCSIZE || !att->fly.pModel || pma_dying(att)) return false;
	const V3 rel = sub(pos_of(me), pos_of(att)); const double r = len(rel); if (r > 1500.0 || r < 1.0) return false;
	return dot(body_of(att).f, unit(rel)) > 0.866 && to_body(body_of(me), sub(pos_of(att), pos_of(me))).x < 0.0; }
static void pma_inner(Pilot& p, AirStrucPtr me, double dt)
{	static const bool on = pma_sw("BOB_INNER", true);
	if (!on) return;
	PmaSt& s = pma_st(me);
	if (!s.init)
	{	s.init = true; s.id = int(me->uniqueID.count);
		const unsigned h = (unsigned(s.id) * 2654435761u >> 16) % 20;	/* the squadron's mix, the same pilot the same in every run: 0 tactician 1 average 2 cavalier 3 timid */
		s.ch = h < 5 ? 0 : h < 9 ? 2 : h < 12 ? 3 : 1;
		if (pma_trace()) { g_pmaN[0]++; fprintf(stderr, "[pma_inner] id=%d nat=%d skill=%d char=%d init\n", s.id, int(me->nationality), int(me->ai.combatskill), s.ch); } }
	s.cs += dt; if (s.cs < 1.0) return;
	const float dts = float(s.cs); s.cs = 0.0;
	const float skl = float(int(me->ai.combatskill)) / float(int(SKILL_HERO));
	float self = 0.1f + 0.6f * skl; if (s.ch == 0) self += 0.1f; if (s.ch == 2) self -= 0.1f;
	self = self < 0.05f ? 0.05f : self > 0.95f ? 0.95f : self;
	const float part = 1.0f - self, fk = s.ch == 3 ? 1.5f : 1.0f;
	const char* ev = 0;
	int kills = 0, friends = 0, mates = 0; AirStrucPtr ld = me->Leader(), fl = me->Follower();
	for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile)
	{	AirStrucPtr b = AirStrucPtr(m); if (b == me || b->Status.size != AIRSTRUCSIZE || !b->classtype || !pma_dying(b)) continue;
		if (b->nationality != me->nationality) { if (b->ai.attacker == me) kills++; }
		else if (b->classtype->aerobaticfactor == AEROBATIC_LOW) continue;	/* a bomber going down is not a friend of his fighter flight */
		else if (b == ld || b == fl || b->Leader() == me || b->Follower() == me) mates++;
		else if (len(sub(pos_of(me), pos_of(b))) < 5000.0) friends++; }
	if (!s.primed) { s.primed = true; s.kills = kills; s.friends = friends; s.mates = mates; }	/* losses before he joined are not news */
	if (kills > s.kills) { s.fear -= 20.0f; ev = "kill"; }
	if (friends > s.friends) { s.fear += 25.0f * fk * part * float(friends - s.friends); ev = "friend-lost"; }
	bool grief = false; const float fear0 = s.fear;
	if (mates > s.mates) { s.fear += 100.0f * fk * part * float(mates - s.mates); grief = true; ev = "mate-lost"; }
	s.kills = kills; s.friends = friends; s.mates = mates;
	if (s.hit) { s.hit = false; s.fear += 80.0f * fk * part; ev = "hit"; }
	const double now = me->timeofday * 0.01;
	AirStrucPtr att = p.danger_id >= 0 ? by_id(p.danger_id) : 0; if (!att || !is_enemy(me, att)) att = 0;
	if (!att && me->ai.attacker && me->ai.attacker->Status.size == AIRSTRUCSIZE) att = AirStrucPtr(me->ai.attacker);
	/* BOB-FAI-DEFENCE-1: the fear of a bandit on his tail is for one he SEES (bob_ai_los, the cockpit view; once a second): the true-geometry
	   test alone gave a skill-90 Bf 109 extending at 170-180 m/s with an unseen Spitfire 500-800 m dead astern (behind the headrest) a
	   panic break every 8 s from 40 s on (QM 12 sC1 s90t1: fear 135 -> 255, ten panic breaks and freezes, 32 hits, the 109 lost). Hits
	   and losses still frighten him as before. BOB_PANIC_SEEN=0: the old test. */
	static const bool s_pseen = !(getenv("BOB_PANIC_SEEN") && !strcmp(getenv("BOB_PANIC_SEEN"), "0"));
	const bool tail = att && pma_on_tail(att, me) && (!s_pseen || ma_ai_los(me, att, 0, 0) == 0);
	if (tail) s.fear += 6.0f * fk * part * dts; else s.fear -= (0.5f + 2.0f * self) * dts;
	if (s.ff && now >= s.ffUntil) { s.ff = false; s.fear += 60.0f * part; ev = "ff-spent"; }
	else if (!s.ff && grief && fear0 > (s.ch == 2 ? 20.0f : 40.0f)) { s.ff = true; s.ffUntil = now + 90.0; ev = "ff-takes-over"; }
	s.fear = s.fear < 0.0f ? 0.0f : s.fear > 255.0f ? 255.0f : s.fear;
	if (ev && pma_trace() && ++g_pmaN[0] < 400) fprintf(stderr, "[pma_inner] t=%.1f id=%d nat=%d skill=%d char=%d self=%.2f %s fear=%.0f%s\n", now, s.id, int(me->nationality), int(me->ai.combatskill), s.ch, self, ev, s.fear, s.ff ? " firefighter" : ""); }

/* s1: panic (PILOT-PANIC-1): fear past what his nerve holds -- base + per x nerve (MA: 100 + 8 x nerve on its 0..15 scale; here nerve
   is bob's 0..255 sub-skill over 17), while a bandit is on him (the defence is running): one of freeze (5 s straight and level),
   panicbreak (a wild break away for 3 s, then a blind dive for 3 s), weighted 3:3, and when damaged a bail-out (weight 2, opt-in
   BOB_PANIC_EJECT=1). 8 s apart at most. BOB_PANIC=0 off; BOB_PANIC_BASE / BOB_PANIC_PER set the threshold. */
static void pma_panic_check(Pilot& p, AirStrucPtr me)
{	static const bool on = pma_sw("BOB_PANIC", true), ej = pma_sw("BOB_PANIC_EJECT", false);
	static const double base = getenv("BOB_PANIC_BASE") ? atof(getenv("BOB_PANIC_BASE")) : 100.0, per = getenv("BOB_PANIC_PER") ? atof(getenv("BOB_PANIC_PER")) : 8.0;
	if (!on || !p.defending || p.danger_id < 0) return;
	if (p.man == M_PANIC || p.man == M_PULLUP || p.man == M_STALL || p.man == M_TERRAIN || p.man == M_OVERSPEED) return;
	PmaSt& s = pma_st(me); const double now = me->timeofday * 0.01;
	if (!s.init || s.ff || now - s.lastPanic < 8.0) return;

	int nv = bdg_nerve(me) / 17; if (nv < 0) nv = 0; if (nv > 15) nv = 15;
	if (!(double(s.fear) > base + per * nv)) return;
	AirStrucPtr d = by_id(p.danger_id); if (!d || !is_enemy(me, d)) return;
	const double wf = 3.0, wb = 3.0, we = (ej && me->AircraftDamaged() && agl(me) > 150.0) ? 2.0 : 0.0;
	const double u = p.rng.u(0.0, wf + wb + we);
	s.pkind = u < wf ? 0 : u < wf + wb ? 1 : 2; s.lastPanic = now; s.npanic++; g_pmaN[1]++;
	s.pside = to_body(body_of(me), sub(pos_of(d), pos_of(me))).y > 0.0 ? 1 : -1;	/* the bandit on his left: break right (+ bank = right wing down) */
	if (pma_trace()) fprintf(stderr, "[pma_panic] t=%.1f id=%d nat=%d fear=%.0f nerve=%d thr=%.0f %s vs %d man=%d\n", now, int(me->uniqueID.count), int(me->nationality), s.fear, nv, base + per * nv,
		s.pkind == 0 ? "freeze" : s.pkind == 1 ? "panicbreak" : "bailout", p.danger_id, p.man);
	if (s.pkind == 2) { Trans_Obj.LaunchCanopyEject(me, *mobileitem::currworld); return; }
	p.stack.clear(); set_man(p, M_PANIC); }
static void pma_panic_fly(Pilot& p, AirStrucPtr me, double dt)
{	PmaSt& s = pma_st(me); (void)dt;
	auto cl = [](double v, double lo, double hi) { return v < lo ? lo : v > hi ? hi : v; };
	p.fire = false; p.rud = 0.0;
	if (s.pkind == 0)	/* freeze: straight and level, 1 g, nothing else */
	{	p.ail = cl(-0.04 * bank_deg(me), -1.0, 1.0); p.elev = cl(-0.02 * pitch_deg(me), -0.3, 0.3);
		if (p.mn_time > 5.0) pop(p);
		return; }
	if (p.mn_time < 3.0)	/* the wild break: roll to 80 deg away from him and pull */
	{	const double tb = 80.0 * s.pside; p.speedMode = 7; p.constPower = 1.0;
		p.ail = cl(0.04 * (tb - bank_deg(me)), -1.0, 1.0); p.elev = fabs(bank_deg(me)) > 50.0 ? 1.0 : 0.2; }
	else if (p.mn_time < 6.0)	/* the blind dive: wings level, nose 30 deg down, full power (not below 800 m) */
	{	p.speedMode = 7; p.constPower = 1.0; p.ail = cl(-0.04 * bank_deg(me), -1.0, 1.0);
		p.elev = agl(me) < 800.0 ? 0.3 : cl(-0.04 * (pitch_deg(me) + 30.0), -0.5, 1.0); }
	else pop(p); }
/* s6: LEARN-1 (MA: "nothing like death to teach you a lesson ... pilots learn about their opponents in real time and adjust"):
   a flight that has been bounced, has lost a member, has seen enemy fighters above it, or an experienced enemy on himself or a
   flightmate flies the rest of the sortie as the fighting-wing doctrine teaches (Shaw; Blesse in MA): the wingman on his fighting-wing
   station clearing the leader's six, no deep chase of a running fighter (out of reach and not closing, the partner left behind, or
   slow), an attacker astern counted from 3 km (the hooks are the FIGHTAI.CPP ones MA's code has). The flag is per flight (leader id).
   Ported from MA's Sabre rules with the MiG/Yalu specifics removed: the "experienced MiG" is an enemy fighter of veteran skill or
   better. BOB_LEARN1=0 off. Trace [pma_learn1] / BOB_TRACE_LEARN1. */
struct PmaLearn { bool on = false; double t = 0.0; int why = 0; };
static std::map<int, PmaLearn> g_pmaLearn;
static bool learn1_off() { static const bool r = getenv("BOB_LEARN1") && !strcmp(getenv("BOB_LEARN1"), "0"); return r; }
static bool learn_on(AirStrucPtr a)
{	if (!a || learn1_off()) return false;
	std::map<int, PmaLearn>::iterator i = g_pmaLearn.find(pma_flight(a)); return i != g_pmaLearn.end() && i->second.on; }
static bool learn_tr() { return pma_trace() || env_on("BOB_TRACE_LEARN1"); }
static bool pma_fighter(AirStrucPtr o) { return o && o->classtype && o->classtype->aerobaticfactor != AEROBATIC_LOW; }
struct PmaL2 { double L = 0.0, K = 0.0; };
static std::map<int, PmaL2> g_pmaL2; static std::map<int, std::pair<int, int> > g_pmaL2t;
static double pma_l2_bias(int sq) { std::map<int, PmaL2>::iterator i = g_pmaL2.find(sq); return i == g_pmaL2.end() ? 0.0 : tanh((0.6 * i->second.K - i->second.L) / 22.0); }
static void learn_check(Pilot& p, AirStrucPtr me)
{	if (learn1_off() || !pma_fighter(me)) return;
	const int fl = pma_flight(me); PmaLearn& L = g_pmaLearn[fl]; if (L.on) return;
	if (p.l2 <= -0.5) { L.on = true; L.t = me->timeofday * 0.01; L.why = 5; g_pmaN[4]++; if (learn_tr()) fprintf(stderr, "[pma_learn2] flight=%d starts cautious (bias %+.3f): LEARN-1 armed by id=%d\n", fl, p.l2, int(me->uniqueID.count)); return; }
	int why = 0, who = -1; const V3 mp = pos_of(me);
	AirStrucPtr d = by_id(p.danger_id);
	if (p.defending && d && pma_fighter(d) && is_enemy(me, d) && p.danger > 0.3) { why = 1; who = int(d->uniqueID.count); }
	for (MobileItemPtr m = mobileitem::GetACList(); m && !why; m = m->nextmobile)
	{	AirStrucPtr o = AirStrucPtr(m); if (o == me || o->Status.size != AIRSTRUCSIZE || !o->classtype) continue;
		if (o->nationality == me->nationality)
		{	if (pma_fighter(o) && pma_flight(o) == fl && (o->Status.deaded || o->Status.deadtime))
			{	std::map<int, Pilot>::iterator oi = g_p.find(int(o->uniqueID.count)); if (oi != g_p.end() && oi->second.init) { why = 2; who = int(o->uniqueID.count); } }
			continue; }
		if (!pma_fighter(o) || o->Status.deaded || o->Status.deadtime) continue;
		const V3 rel = sub(pos_of(o), mp); const double r = len(rel); if (r > 12000.0) continue;
		const bool exp = int(o->ai.combatskill) >= int(SKILL_VETERAN);
		if (r < 5000.0 && exp && ma_ai_los(me, o, 0, 0) == 0) { why = 4; who = int(o->uniqueID.count); break; }
		if (exp && r < 3000.0)	/* on a flightmate: his nose on him from inside 3 km */
		{	for (MobileItemPtr n = mobileitem::GetACList(); n; n = n->nextmobile)
			{	AirStrucPtr f = AirStrucPtr(n); if (f == me || f->nationality != me->nationality || f->Status.size != AIRSTRUCSIZE || f->Status.deaded || f->Status.deadtime || pma_flight(f) != fl) continue;
				const V3 fr = sub(pos_of(f), pos_of(o)); const double fd = len(fr);
				if (fd < 3000.0 && dot(body_of(o).f, unit(fr)) > 0.85) { why = 4; who = int(o->uniqueID.count); break; } }
			if (why) break; }
		if (rel.z > 500.0 && ma_ai_los(me, o, 0, 0) == 0) { why = 3; who = int(o->uniqueID.count); } }
	if (!why) return;
	L.on = true; L.t = me->timeofday * 0.01; L.why = why; g_pmaN[4]++;
	if (learn_tr()) fprintf(stderr, "[pma_learn1] t=%.1f flight=%d learns (%s) by id=%d from %d man=%d\n", L.t, fl, why == 1 ? "bounced" : why == 2 ? "lost a member" : why == 3 ? "enemies above" : "experienced enemy", int(me->uniqueID.count), who, p.man); }
/* a cautious pilot breaks off a chase that has no business being chased: true when he did */
static bool learn_chase_off(Pilot& p, AirStrucPtr me, AirStrucPtr t)
{	if (!learn_on(me) || !pma_fighter(t) || p.defending) return false;
	const V3 rel = sub(pos_of(t), pos_of(me)); const double d = len(rel);
	const double clos = -dot(sub(vel_of(t), vel_of(me)), unit(rel));	/* + = closing */
	AirStrucPtr pa = pair_wingman(me); if (!pa) pa = pair_leader(me);
	const double pd = pa ? len(sub(pos_of(pa), pos_of(me))) : 0.0;
	int why = 0;
	if (p.mn_time < 15.0) return false;	/* a chase, not a first sight of a distant fighter */
	if (d < 1100.0 && dot(unit(to_body(body_of(me), rel)), v3(1.0, 0.0, 0.0)) > 0.8 && clos > -25.0 && p.danger < 0.3) return false;	/* a winnable shot is taken */
	if (d > 3000.0 && clos < 15.0) why = 1;
	else if (pa && pd > 1500.0 && d > 800.0 && clos < 30.0) why = 2;	/* the chase split the pair; the pair is kept inside 1.5 km */
	else if (d > 1500.0 && ias(me) < 1.15 * corner_ias(me)) why = 4;
	if (!why) return false;
	if (me->timeofday * 0.01 - p.lnOffT < 20.0) return false;	/* hysteresis: at most one break-off in 20 s */
	AirStrucPtr l = t->leader ? t->Leader() : t; p.lnBan = l ? int(l->uniqueID.count) : int(t->uniqueID.count); p.lnBanT = me->timeofday * 0.01 + 45.0;
	g_pmaN[4]++;
	if (learn_tr()) fprintf(stderr, "[pma_learn1] t=%.1f id=%d breaks off the chase of %d (%s) d=%.0f clos=%.0f partner=%.0f ias=%.0f\n", me->timeofday * 0.01, int(me->uniqueID.count), int(t->uniqueID.count),
		why == 1 ? "running" : why == 2 ? "partner left" : "slow", d, clos, pd, ias(me));
	p.lnOffT = me->timeofday * 0.01;
	p.tgt = -1; p.stack.clear(); set_man(p, M_NONE); p.speedMode = 6;
	AirStrucPtr pl = pair_leader(me);
	if (pl) { p.airClient = int(pl->uniqueID.count); wingman_attacks(p); }	/* a wingman: back on his fighting-wing station, whatever the distance */
	else if (pa && pd > 800.0) { p.airClient = int(pa->uniqueID.count); p.followOff = v3(150.0, 0.0, 0.0); set_man(p, M_REJOIN); }	/* a leader: back to his wingman */
	else set_man(p, M_GAIN);
	return true; }

/* s7: LEARN-2 (MA): each squadron remembers its losses (L) and kills (K) from period to period, in memory for this session only (the
   save sidecar MA writes is not ported: bob's save code is not touched). Per period L and K decay x0.9, the period's tallies are added;
   bias = tanh((0.6 K - L) / 22) is -1 (cautious) .. +1 (bold). A pilot of a squadron at bias <= -0.5 starts with LEARN-1 armed. A
   period is a game day (the time of day wraps) or BOB_LEARN2_PERIOD=<s> of game time. OPT-IN as in MA: BOB_LEARN2=1; test seed
   BOB_LEARN2_SEED="sq:L:K;sq:L:K". Losses and kills are counted by watching fighters die (the fighter AI's own scan, once a game second). */
static bool l2_on() { static const bool r = getenv("BOB_LEARN2") && strcmp(getenv("BOB_LEARN2"), "0"); return r; }
static void pma_l2_scan(AirStrucPtr me)
{	if (!l2_on()) return;
	static bool seeded = false; if (!seeded) { seeded = true; const char* e = getenv("BOB_LEARN2_SEED");
		for (const char* s = e; s && *s;) { int sq; double l, k; if (sscanf(s, "%d:%lf:%lf", &sq, &l, &k) == 3) { g_pmaL2[sq].L = l; g_pmaL2[sq].K = k; if (pma_trace()) fprintf(stderr, "[pma_learn2] seed sq=%d L=%.2f K=%.3f bias=%+.3f\n", sq, l, k, pma_l2_bias(sq)); } s = strchr(s, ';'); if (s) s++; } }
	static double lastTod = -1e9, periodStart = -1e9; static std::map<int, bool> counted;
	const double now = me->timeofday * 0.01; if (now == lastTod) return;
	static const double per = getenv("BOB_LEARN2_PERIOD") ? atof(getenv("BOB_LEARN2_PERIOD")) : 0.0;
	const bool fold = now < lastTod - 1000.0 || (per > 0.0 && periodStart > -1e8 && now - periodStart >= per);
	if (periodStart < -1e8 || fold) periodStart = now;
	lastTod = now;
	if (fold)
	{	for (std::map<int, PmaL2>::iterator i = g_pmaL2.begin(); i != g_pmaL2.end(); ++i) { i->second.L *= 0.9; i->second.K *= 0.9; }
		for (std::map<int, std::pair<int, int> >::iterator t = g_pmaL2t.begin(); t != g_pmaL2t.end(); ++t) { g_pmaL2[t->first].L += t->second.first; g_pmaL2[t->first].K += t->second.second; }
		for (std::map<int, PmaL2>::iterator i = g_pmaL2.begin(); i != g_pmaL2.end(); ++i) { g_pmaN[5]++; if (pma_trace()) fprintf(stderr, "[pma_learn2] period sq=%d L=%.3f K=%.3f bias=%+.3f\n", i->first, i->second.L, i->second.K, pma_l2_bias(i->first)); }
		g_pmaL2t.clear(); }
	for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile)
	{	AirStrucPtr b = AirStrucPtr(m); if (b->Status.size != AIRSTRUCSIZE || !pma_fighter(b) || !pma_dying(b) || counted[int(b->uniqueID.count)]) continue;
		counted[int(b->uniqueID.count)] = true; g_pmaL2t[int(b->ai.squadnum())].first++;
		AirStrucPtr k = b->ai.attacker ? AirStrucPtr(b->ai.attacker) : 0; if (k && k->Status.size == AIRSTRUCSIZE && k->nationality != b->nationality) g_pmaL2t[int(k->ai.squadnum())].second++;
		if (pma_trace()) fprintf(stderr, "[pma_learn2] event loss sq=%d kill sq=%d\n", int(b->ai.squadnum()), k ? int(k->ai.squadnum()) : -1); } }
/* once per one_tick: the fear model, the panic test (every 8th tick), the squadron memory */
static void pma_tick(Pilot& p, AirStrucPtr me, double dt)
{	pma_inner(p, me, dt);
	if ((p.tick & 7) == 5) pma_panic_check(p, me);
	pma_l2_scan(me);
	{	PmaSt& s = pma_st(me); if (!s.l2set && l2_on()) { s.l2set = true; p.l2 = pma_l2_bias(int(me->ai.squadnum())); if (pma_trace() && p.l2 != 0.0) fprintf(stderr, "[pma_learn2] pilot id=%d sq=%d bias=%+.3f\n", int(me->uniqueID.count), int(me->ai.squadnum()), p.l2); } }
	if (pma_trace() && (p.tick % 20000) == 1) fprintf(stderr, "[pma_count] t=%.0f inner=%ld panic=%ld learn1=%ld learn2=%ld\n", me->timeofday * 0.01, g_pmaN[0], g_pmaN[1], g_pmaN[4], g_pmaN[5]); }

/* CTRLFAIL-1219 (PO 12-19): an AI fighter whose flight controls are shot about breaks off -- it runs for home, or, when the
   controls are too far gone to fly home, the pilot bails out (over land if he can get there) -- unless he is panicking.
   Included from MOVEALL.CPP after the coolant model (BOB-HIST-3), whose tables and bail-out sequence it shares.

   The damage the flight model knows (ELMT.CPP, MODEL.CPP; there is no separate cable, trim or hinge state in this game):
     TAIL     tailplane with the elevator: its lift and the elevator's x (1 - TAIL/512), nothing when shot away (255)
     FINL/R   fin with the rudder: x (1 - FIN/512), nothing at 255
     L/RWOUT  outer wing panels with the ailerons: lift and moments x (1 - d/256), nothing at 255; a difference rolls him
     ENGINE   with FRONT, Rowan's engine power x (1 - d/255), seized at 254 (ENGINE.CPP)
   Authority per axis (1 = undamaged): pitch e, roll a (mean of the outer panels; asym the difference), yaw r, power pwr.
   Decision (once, when the damage first passes a threshold, re-checked each second while it rises):
     RUN FOR HOME  any control surface at Rowan's first damage level BS_DAMLV1 (85): elevator or rudder <= 83 % (TAIL/FIN >= 85),
                   an aileron panel <= 67 % (outer wing >= 85); or the engine at BS_DAMLV1 with power left. Historically the pilot
                   with a damaged tail or aileron broke off and nursed the aircraft home (Luftwaffe pilots over the Channel for
                   France, RAF pilots for their base), straight and level as far as he could.
     BAIL OUT      the tailplane / elevator shot away (TAIL 255: no pitch control -- a jammed or severed elevator), an aileron panel
                   shot away (outer wing 255), elevator <= 60 % (TAIL >= 205) together with aileron or rudder <= 60 %, the engine dead
                   with any control damage, or (measured, while running home) the aircraft cannot be held: 3 of the last 4 six-second
                   windows with a load-factor swing over 3 g, or sinking faster than 25 m/s under 400 m.
                   Over land and 150 m or more above it: bail out now. Over the sea: if he can still fly (pitch control and power or
                   height) and land is within his reach, steer for it and bail out over the coast; otherwise bail out over the sea
                   (the Seenotdienst and the RAF's air-sea rescue picked pilots out of the Channel), or ditch under 150 m.
     PANIC         a pilot who is panicking (the fighter AI's panic episode M_PANIC, or fear above what his nerve holds -- the
                   PILOT-PANIC-1 threshold; Rowan's PANICTURN for a pilot the game flies) makes no plan and follows none: he keeps
                   fighting or flailing as the panic model flies him (its own opt-in panic bail-out stays as it is). The plan is
                   made, or resumed, once he is calm again.
   CTRLMERGE-1220 (PO 12-20, "do what is historically accurate"; sources in PORT.md): GLIDE -- the engine dead with the controls still
                 answering (pitch, roll and yaw >= 60 %): no bail-out but a forced landing over land (the pilot's notes' long flat glide,
                 the many fighters that "force-landed" in 1940), over the sea a glide for the coast within 8:1 reach and a forced landing
                 there. Over the sea with no land in reach a Luftwaffe pilot who can still hold the aircraft (pitch >= 40 %) makes a
                 controlled WATER LANDING (Galland's advice: dinghy and sea dye, the Seenotdienst); an RAF pilot bails out (the pilot's
                 notes: abandon rather than ditch; a life jacket, no dinghy). The DIVE away from a pursuer is the fighter AI's
                 (FIGHTAI_CTRLDMG.INC, BOB_CTRLDMG_DIVE=0 turns it off).
   Who flies it: the fighter AI (BOB_FAI, the default) flies RUN and the steer for land with detuned laws (FIGHTAI_CTRLDMG.INC).
   A pilot the game flies (BOB_FAI=0) is given Rowan's MANOEUVRE_GOHOME. The bail-out is the coolant model's: canopy, parachute
   (Rowan's LaunchCanopyEject / LaunchParachute: the diary books the pilot out), the empty aircraft glides down (AUTO_DEATHGLIDE).
   Nothing here reads a clock or a random stream before the first decision: an aircraft without control damage flies exactly as
   before. BOB_CTRLDMG=0: none of this (old behaviour). BOB_TRACE_CTRLDMG=1: decisions [ai-ctrl-damage] and a per-frame [cdtr]
   line for every damaged AI fighter (=2: every AI fighter). Test hook BOB_TEST_CTRLDMG="<sec>:<who>:<part>=<v>[/<part>=<v>..][,..]"
   sets damage bytes at <sec> s of sim time; who = enemy (the first AI fighter not on the player's side), player, t<shape> or an id;
   part = tail finl finr lwo rwo lwi rwi eng front. */
extern long bdg_simtime_cs;
int bob_fai_cd_query(AirStrucPtr a, int* man, float* fear, float* thr, double* elev, double* ail);	/* FIGHTAI.CPP (FIGHTAI_CTRLDMG.INC) */
void bob_fai_cd_set(AirStrucPtr a, int plan, double tx_m, double tz_m);
int bob_fai_cd_diving(AirStrucPtr a);	/* CTRLMERGE-1220: 1 diving, 2 pulling out (FIGHTAI_CTRLDMG.INC) */
static int bob_cd_on() { static int on = -1; if (on < 0) { const char* e = getenv("BOB_CTRLDMG"); on = (e && e[0] == '0') ? 0 : 1; } return on; }
static int bob_cd_tr() { static int t = -1; if (t < 0) { const char* e = getenv("BOB_TRACE_CTRLDMG"); t = e ? atoi(e) : 0; } return t; }
enum { CDP_NONE = 0, CDP_HOME = 1, CDP_LAND = 2, CDP_BAIL = 3, CDP_DITCH = 4, CDP_OUT = 5 };
static const char* const bob_cd_name[] = { "none", "RUN FOR HOME", "STEER FOR LAND", "BAIL OUT", "DITCH", "out" };
struct BobCd { unsigned key; int plan, lvl, bailing, panicked, nwin, winbad[4], sinkT; float bailt, win, gmin, gmax, since, panT; double tx, tz; };
static BobCd bob_cd_tab[512];
static BobCd* bob_cd_find(unsigned id, bool make)
{	const unsigned key = id + 1; unsigned h = (key * 2654435761u >> 12) & 511;
	for (int n = 0; n < 512; n++, h = (h + 1) & 511)
	{	BobCd& e = bob_cd_tab[h];
		if (e.key == key) return &e;
		if (e.key == 0) { if (!make) return NULL; memset(&e, 0, sizeof e); e.key = key; return &e; } }
	return NULL; }
struct BobCdAuth { float e, a, r, asym, pwr; int tail, finl, finr, lwo, rwo, lwi, rwi, eng; };
static float bob_cd_fac(int b, float div) { return b >= 255 ? 0.f : 1.f - float(b) / div; }
static bool bob_cd_auth(AirStrucPtr ac, BobCdAuth& u)
{	if (ac->Anim == NULL || ac->fly.numinsag || SHAPESTUFF.GetShapePtr(ac->shape)->AnimDataSize != AIRCRAFTANIM) return false;
	AircraftAnimData* d = (AircraftAnimData*)ac->Anim;
	u.tail = d->TAIL; u.finl = d->FINLEFT; u.finr = d->FINRIGHT; u.lwo = d->LEFTWINGOUT; u.rwo = d->RIGHTWINGOUT; u.lwi = d->LEFTWINGIN; u.rwi = d->RIGHTWINGIN;
	u.e = bob_cd_fac(u.tail, 512.f);
	const float fl = bob_cd_fac(u.lwo, 256.f), fr = bob_cd_fac(u.rwo, 256.f);
	u.a = fl < fr ? fl : fr; u.asym = fabsf(fl - fr) + 0.5f * fabsf(bob_cd_fac(u.lwi, 256.f) - bob_cd_fac(u.rwi, 256.f));
	const float rl = bob_cd_fac(u.finl, 512.f), rr = bob_cd_fac(u.finr, 512.f); u.r = rl < rr ? rl : rr;
	int eng = 255 - (255 - int(d->ENGINELEFT)) * (255 - int(d->FRONT)) / 255;
	if (ac->classtype && int(ac->classtype->visible) == int(ME110)) eng = (eng < int(d->ENGINERIGHT)) ? (eng + int(d->ENGINERIGHT)) / 2 : (eng + int(d->ENGINERIGHT)) / 2;
	u.eng = eng; u.pwr = eng >= 254 ? 0.f : 1.f - float(eng) / 255.f;
	return true; }
/* 0 nothing to do, 1 run for home, 2 bail out, 3 glide down (engine dead, controls answer); why says which. Severity: 0 < 1 < 3 < 2 */
static int bob_cd_rank(int l) { return l == 3 ? 2 : l == 2 ? 3 : l; }
static int bob_cd_level(const BobCdAuth& u, const char** why)
{	const bool ctl = u.tail >= int(BS_DAMLV1) || u.finl >= int(BS_DAMLV1) || u.finr >= int(BS_DAMLV1) || u.lwo >= int(BS_DAMLV1) || u.rwo >= int(BS_DAMLV1);
	if (u.tail >= 255) { *why = "tailplane and elevator shot away: no pitch control"; return 2; }
	if (u.lwo >= 255 || u.rwo >= 255) { *why = "an aileron panel shot away"; return 2; }
	if (u.e <= 0.6f && (u.a <= 0.6f || u.r <= 0.6f)) { *why = "elevator and aileron/rudder badly damaged"; return 2; }
	/* CTRLMERGE-1220 (history): an engine dead with the controls still answering (pitch, roll and yaw >= 60 %) is a glide to a forced
	   landing (the pilot's notes' long flat glide at ~130 mph IAS; the many fighters "force-landed" in 1940), not a bail-out */
	if (ctl && u.pwr <= 0.f) { if (u.e >= 0.6f && u.a >= 0.6f && u.r >= 0.6f) { *why = "engine dead, the controls answer: glide"; return 3; } *why = "engine dead and controls damaged"; return 2; }
	if (u.tail >= int(BS_DAMLV1)) { *why = "elevator damaged"; return 1; }
	if (u.lwo >= int(BS_DAMLV1) || u.rwo >= int(BS_DAMLV1)) { *why = "aileron damaged"; return 1; }
	if (u.finl >= int(BS_DAMLV1) || u.finr >= int(BS_DAMLV1)) { *why = "rudder damaged"; return 1; }
	if (u.eng >= int(BS_DAMLV1) && u.pwr > 0.f) { *why = "engine damaged, power left"; return 1; }
	return 0; }
static bool bob_cd_sea_at(SLong x, SLong z, SLong y)
{	COORDS3D c; c.X = x; c.Y = y; c.Z = z; UByte at = 0xFF; Land_Scape.GetGroundLevel(c, &at, true); return at == AT_sea; }
/* the nearest land within reach_km, on 16 headings in 1 km steps: true, its distance and a point 3 km inland on that bearing.
   CTRLMERGE-1220 (history): the home side's coast first -- a Luftwaffe pilot over the Channel glided for France, an RAF pilot for
   England -- when it is within reach (a bearing within 67.5 deg of home, hx/hz) and at most 10 km farther than the nearest land;
   else the nearest land (captivity before the sea: *own false). BOB_TEST_CTRLDMG_REACH=<km>: a test cap on the reach (the water landing, in QM 12's narrow Channel). */
static bool bob_cd_land_near(AirStrucPtr ac, float reach_km, double& lx, double& lz, float& dkm, double hx, double hz, bool* own)
{	{ static float cap = -2.f; if (cap < -1.f) { const char* e = getenv("BOB_TEST_CTRLDMG_REACH"); cap = e ? float(atof(e)) : -1.f; } if (cap >= 0.f && reach_km > cap) reach_km = cap; }
	const double hb = atan2(hx - ac->World.X, hz - ac->World.Z);
	bool found = false, foundOwn = false; dkm = 1e9f; float dOwn = 1e9f; double ox = 0, oz = 0;
	for (int h = 0; h < 16; h++)
	{	const double a = h * (6.283185307 / 16.0), sx = sin(a), cz = cos(a);
		double da = fabs(a - hb); while (da > 3.14159265) da = fabs(da - 6.283185307);
		const bool homeSide = da <= 67.5 / 57.29578;
		for (float k = 1.f; k <= reach_km && (k < dkm || (homeSide && k < dOwn)); k += 1.f)
		{	const SLong x = SLong(ac->World.X + sx * k * 100000.0), z = SLong(ac->World.Z + cz * k * 100000.0);
			if (!bob_cd_sea_at(x, z, ac->World.Y))	/* aim 3 km inland, past the coast: he bails out as he crosses it */
			{	const double px = ac->World.X + sx * (k + 3.f) * 100000.0, pz = ac->World.Z + cz * (k + 3.f) * 100000.0;
				if (k < dkm) { found = true; dkm = k; lx = px; lz = pz; }
				if (homeSide && k < dOwn) { foundOwn = true; dOwn = k; ox = px; oz = pz; }
				break; } } }
	if (foundOwn && dOwn > dkm + 10.f) foundOwn = false;	/* not more than 10 km (about a minute) farther than the nearest land: a pilot who must get out does not fly on for long (judgement) */
	if (foundOwn) { dkm = dOwn; lx = ox; lz = oz; }
	if (own) *own = foundOwn;
	return found; }
/* the way home: the home base, else the nation's side of the Channel (south-east for the Luftwaffe, north-west for the RAF) */
static void bob_cd_home(AirStrucPtr ac, double& tx, double& tz, float& km, const char** what)
{	if (ac->ai.homebase) { tx = double(ac->ai.homebase->World.X); tz = double(ac->ai.homebase->World.Z); *what = "home base"; }
	else { const bool lw = ac->nationality == NAT_LUF; tx = ac->World.X + (lw ? 0.5 : -0.5) * 100000.0 * 60.0; tz = ac->World.Z + (lw ? -0.866 : 0.866) * 100000.0 * 60.0; *what = lw ? "no home base: south-east for France" : "no home base: north-west"; }
	km = float(sqrt((tx - ac->World.X) * (tx - ac->World.X) + (tz - ac->World.Z) * (tz - ac->World.Z)) / 100000.0); }
/* the fighters: Spitfire, Hurricane, Defiant, Bf 109, Bf 110. Not by Rowan's aerobatic factor: the Ju 87 is AEROBATIC_MEDIUM
   too, and a Stuka holed by a convoy's flak is not a fighter pilot breaking off (the combat soak's Ju 87 raid, 12-19) */
static bool bob_cd_fighter(AirStrucPtr ac)
{	switch (int(ac->classtype->visible)) { case int(SPIT): case int(HURR): case int(DEF): case int(ME109): case int(ME110): return true; default: return false; } }
static double bob_cd_n(AirStrucPtr ac) { const MODEL* m = ac->fly.pModel; return (m && m->Mass > 0) ? m->NettForce.y / (m->Mass * GRAVITY) : 1.0; }
static void bob_cd_bail_now(AirStrucPtr ac, BobCd* e, const char* where, float agl)
{	e->plan = CDP_BAIL; ac->BreakForm();
	Trans_Obj.LaunchCanopyEject(ac, *mobileitem::currworld);	/* above 4000 ft the game's own jettison also launches the parachute */
	if (ac->weap.Ejected) { e->plan = CDP_OUT; Manual_Pilot.DeathSequenceOverrideDiary(ac, AUTO_DEATHGLIDE); }
	else { e->bailing = 1; e->bailt = 150.f; }	/* below it the pilot opens the canopy by hand: out 1.5 s later (the coolant model's order) */
	if (bob_cd_tr()) fprintf(stderr, "[ai-ctrl-damage] t=%.2f id=%d BAILS OUT %s, alt %d m, %.0f m above it%s\n", bdg_simtime_cs * 0.01, int(ac->uniqueID.count), where,
		int(ac->World.Y / 100), double(agl), ac->weap.Ejected ? ": out at once (canopy jettison launched the parachute)" : ": canopy by hand"); }
/* CTRLMERGE-1220: a forced landing / a controlled water landing: Rowan's glide down (AUTO_DEATHGLIDE), the pilot stays in */
static void bob_cd_glide(AirStrucPtr ac, BobCd* e, const char* what, float agl)
{	e->plan = CDP_DITCH; ac->BreakForm(); Manual_Pilot.DeathSequenceOverrideDiary(ac, AUTO_DEATHGLIDE); bob_fai_cd_set(ac, 0, 0, 0);
	if (bob_cd_tr()) fprintf(stderr, "[ai-ctrl-damage] t=%.2f id=%d decision %s, %.0f m up\n", bdg_simtime_cs * 0.01, int(ac->uniqueID.count), what, double(agl)); }
static void bob_cd_tick_ac(AirStrucPtr ac, int dt_cs)
{	if (!ac || ac->Status.size != AIRSTRUCSIZE || !ac->classtype || ac->Anim == NULL) return;
	const bool isplayer = (ac == Persons2::PlayerSeenAC || ac == Persons2::PlayerGhostAC);
	{	/* the test hook: damage bytes at <sec> s of sim time (the frame-time sum, like BOB_TEST_COOLANT: deterministic) */
		static int nt = -1; static struct { int sec, shp, nv; unsigned id; bool pl, en, done; int off[8], val[8]; } T[4];
		if (nt < 0) { nt = 0; const char* v = getenv("BOB_TEST_CTRLDMG");
			while (v && *v && nt < 4) { char who[32] = "", parts[160] = ""; int s = 0;
				if (sscanf(v, "%d:%31[^:,]:%159[^,]", &s, who, parts) < 3) break;
				T[nt].sec = s; T[nt].pl = !strcmp(who, "player"); T[nt].en = !strcmp(who, "enemy"); T[nt].shp = who[0] == 't' ? atoi(who + 1) : 0;
				T[nt].id = (T[nt].pl || T[nt].en || T[nt].shp) ? 0 : unsigned(strtoul(who, NULL, 0)); T[nt].nv = 0;
				static const char* const P[] = { "tail", "finl", "finr", "lwo", "rwo", "lwi", "rwi", "eng", "front" };
				for (char* tok = strtok(parts, "/"); tok && T[nt].nv < 8; tok = strtok(NULL, "/"))
				{	char nm[16] = ""; int val = 0; if (sscanf(tok, "%15[^=]=%d", nm, &val) != 2) continue;
					for (int q = 0; q < 9; q++) if (!strcmp(nm, P[q])) { T[nt].off[T[nt].nv] = q; T[nt].val[T[nt].nv] = val; T[nt].nv++; } }
				nt++; v = strchr(v, ','); if (v) v++; } }
		for (int q = 0; q < nt; q++)
		{	if (T[q].done || bdg_simtime_cs < long(T[q].sec) * 100) continue;
			bool me = false;
			if (T[q].pl) me = (ac == Persons2::PlayerSeenAC);
			else if (T[q].id) me = unsigned(ac->uniqueID.count) == T[q].id;
			else if (!isplayer && bob_cd_fighter(ac) && !ac->fly.numinsag && SHAPESTUFF.GetShapePtr(ac->shape)->AnimDataSize == AIRCRAFTANIM
			         && (T[q].shp ? int(ac->classtype->visible) == T[q].shp : (Persons2::PlayerSeenAC && ac->nationality != Persons2::PlayerSeenAC->nationality))) me = true;
			if (!me) continue;
			T[q].done = true;
			AircraftAnimData* ad = (AircraftAnimData*)ac->Anim;
			UByte* const B[9] = { &ad->TAIL, &ad->FINLEFT, &ad->FINRIGHT, &ad->LEFTWINGOUT, &ad->RIGHTWINGOUT, &ad->LEFTWINGIN, &ad->RIGHTWINGIN, &ad->ENGINELEFT, &ad->FRONT };
			for (int k = 0; k < T[q].nv; k++) { UByte* b = B[T[q].off[k]]; *b = UByte(T[q].val[k] > 255 ? 255 : T[q].val[k] < 0 ? 0 : T[q].val[k]); }	/* set the byte (ForceDamage resets next frame) */
			fprintf(stderr, "[ai-ctrl-damage] test: t=%.2f id=%d nat=%d type=%d damage set (%d bytes), alt %d m\n", bdg_simtime_cs * 0.01, int(ac->uniqueID.count), int(ac->nationality),
			        int(ac->classtype->visible), T[q].nv, int(ac->World.Y / 100)); } }
	if (isplayer || ac->uniqueID.commsmove || !bob_cd_fighter(ac)) return;
	BobCdAuth u; if (!bob_cd_auth(ac, u)) return;
	BobCd* e = bob_cd_find(ac->uniqueID.count, false);
	const int tr = bob_cd_tr();
	if (tr && (tr >= 2 || e || u.tail || u.finl || u.finr || u.lwo || u.rwo || u.eng >= int(BS_DAMLV1)) && ac->fly.pModel)
	{	/* [cdtr]: one line per frame: the replay lab's channels come from x/y/alt; n is the model's own load factor */
		int man = -1; float fear = 0.f, thr = 0.f; double el = 0.0, al = 0.0; const int pan = bob_fai_cd_query(ac, &man, &fear, &thr, &el, &al);
		fprintf(stderr, "[cdtr] t=%.2f id=%d nat=%d mc=%d rman=%d fman=%d pan=%d fear=%.0f x=%.1f y=%.1f alt=%.1f vy=%.2f n=%.2f pitch=%.1f bank=%.1f v=%.1f el=%.3f ai=%.3f mel=%d plan=%d e=%.2f a=%.2f r=%.2f pwr=%.2f dmg=%d/%d/%d/%d/%d/%d\n",
			bdg_simtime_cs * 0.01, int(ac->uniqueID.count), int(ac->nationality), int(ac->movecode), int(ac->ai.manoeuvre), man, pan, double(fear),
			ac->World.X * 0.01, ac->World.Z * 0.01, ac->World.Y * 0.01, ac->vel_y * 1e-4, bob_cd_n(ac), double(SWord(ac->pitch)) * (180.0 / 32768.0), double(SWord(ac->roll)) * (180.0 / 32768.0),
			sqrt(double(ac->vel_x) * ac->vel_x + double(ac->vel_y) * ac->vel_y + double(ac->vel_z) * ac->vel_z) * 1e-4, el, al, int(ac->fly.pModel->Elevator), e ? e->plan : 0,
			double(u.e), double(u.a), double(u.r), double(u.pwr), u.tail, u.finl, u.finr, u.lwo, u.rwo, u.eng); }
	if (!bob_cd_on()) return;
	if (e && e->bailing && (e->bailt -= float(dt_cs)) <= 0.f)
	{	e->bailing = 0; e->plan = CDP_OUT;
		AircraftAnimData* ad = (AircraftAnimData*)ac->Anim; if (ad->CANOPY != BS_DEAD) ad->CANOPY = BS_DEAD;
		Trans_Obj.LaunchParachute(ac, ac->World, 0, *mobileitem::currworld);
		if (tr) fprintf(stderr, "[ai-ctrl-damage] t=%.2f id=%d OUT: ejected=%d alt %d m; the empty aircraft glides down\n", bdg_simtime_cs * 0.01, int(ac->uniqueID.count), int(ac->weap.Ejected), int(ac->World.Y / 100));
		ac->BreakForm(); Manual_Pilot.DeathSequenceOverrideDiary(ac, AUTO_DEATHGLIDE); return; }
	if (e && (e->plan == CDP_OUT || e->plan == CDP_BAIL || e->plan == CDP_DITCH)) return;
	if (ac->Status.deaded || ac->Status.deadtime || ac->weap.Ejected) return;
	{	BobCool* c = bob_cool_find(ac->uniqueID.count, false); if (c && (c->glided || c->bailing)) return; }	/* the coolant model has him (seized engine) */
	const int mc = int(ac->movecode);
	if (!(mc == AUTO_COMBAT || mc == AUTO_FOLLOWWP || mc == AUTO_COVER || mc == AUTO_FOLLOWTHELEADER || mc == AUTO_BOMB)) return;
	const char* why = ""; int lvl = bob_cd_level(u, &why);
	if (!lvl && !e) return;	/* the common case: no control damage, nothing read, nothing changed */
	if (!e) { e = bob_cd_find(ac->uniqueID.count, true); if (!e) return; }
	UByte at = 0; const SLong gl = Land_Scape.GetGroundLevel(ac, &at, true);
	const float agl = float(ac->World.Y - gl) / 100.f; const bool sea = (at == AT_sea);
	if (e->plan == CDP_HOME || e->plan == CDP_LAND)
	{	/* measured flyability while he flies the plan: the load-factor swing per 6 s window and the sink near the ground */
		const float n = float(bob_cd_n(ac)); e->since += dt_cs * 0.01f;
		{	int m0; float f0, t0; double e0, a0;	/* a panic episode's flailing is the pilot, not the aircraft: that window does not count */
			if ((bob_fai_cd_query(ac, &m0, &f0, &t0, &e0, &a0) > 0 && m0 == 140) || bob_fai_cd_diving(ac)) { e->win = 0.f; e->gmin = 9.f; e->gmax = -9.f; e->sinkT = 0; } }	/* CTRLMERGE-1220: nor his dive */
		if (n < e->gmin) e->gmin = n; if (n > e->gmax) e->gmax = n;
		if ((e->win += dt_cs * 0.01f) >= 6.f)
		{	e->winbad[e->nwin & 3] = (e->gmax - e->gmin > 3.f) ? 1 : 0; e->nwin++; e->win = 0.f; e->gmin = 9.f; e->gmax = -9.f;
			const int bad = e->winbad[0] + e->winbad[1] + e->winbad[2] + e->winbad[3];
			if (e->nwin >= 4 && bad >= 3 && lvl != 2) { lvl = 2; why = "cannot hold it: the load factor swings over 3 g"; } }
		if (ac->vel_y * 1e-4 < -25.0 && agl < 400.f) { if ((e->sinkT += dt_cs) > 300 && lvl != 2) { lvl = 2; why = "cannot hold it: sinking over 25 m/s under 400 m"; } } else e->sinkT = 0;
		if (e->plan == CDP_LAND && !sea && e->lvl == 3) { bob_cd_glide(ac, e, "FORCED LANDING over land (glided to the coast)", agl); return; }
		if (e->plan == CDP_LAND && !sea && agl >= 150.f) { bob_cd_bail_now(ac, e, "over land (steered for the coast)", agl); return; }
		if (e->plan == CDP_LAND && agl < 150.f) { e->plan = CDP_DITCH; if (tr) fprintf(stderr, "[ai-ctrl-damage] t=%.2f id=%d too low to bail out (%.0f m) short of land: DITCH\n", bdg_simtime_cs * 0.01, int(ac->uniqueID.count), double(agl));
			ac->BreakForm(); Manual_Pilot.DeathSequenceOverrideDiary(ac, AUTO_DEATHGLIDE); bob_fai_cd_set(ac, 0, 0, 0); return; } }
	if (bob_cd_rank(lvl) <= bob_cd_rank(e->lvl) && e->plan != CDP_NONE) return;	/* nothing new */
	/* panic: no plan while he panics (the fighter AI's panic episode or fear past his nerve; Rowan's PANICTURN) */
	int fman = -1; float fear = 0.f, thr = 0.f; double el, al; const int pan = bob_fai_cd_query(ac, &fman, &fear, &thr, &el, &al);
	const bool panicking = pan > 0 || (pan < 0 && ac->ai.manoeuvre == MANOEUVRE_PANICTURN);
	if (panicking)
	{	if (!e->panicked || bdg_simtime_cs * 0.01f - e->panT > 10.f)
		{	e->panicked = 1; e->panT = bdg_simtime_cs * 0.01f;
			if (tr) fprintf(stderr, "[ai-ctrl-damage] t=%.2f id=%d nat=%d %s (%s) but PANICKING (%s, fear %.0f, nerve holds %.0f): no plan, he flies on as the panic takes him\n",
				bdg_simtime_cs * 0.01, int(ac->uniqueID.count), int(ac->nationality), lvl == 2 ? "should bail out" : lvl == 3 ? "should glide down" : "should run for home", why, fman == 140 ? "panic episode" : pan > 0 ? "fear past his nerve" : "PANICTURN",
				double(fear), double(thr)); }
		return; }
	if (e->panicked && tr) fprintf(stderr, "[ai-ctrl-damage] t=%.2f id=%d calm again (fear %.0f < %.0f)\n", bdg_simtime_cs * 0.01, int(ac->uniqueID.count), double(fear), double(thr));
	e->panicked = 0; e->lvl = lvl;
	double hx, hz; float hkm; const char* hwhat; bob_cd_home(ac, hx, hz, hkm, &hwhat);
	if (tr) fprintf(stderr, "[ai-ctrl-damage] t=%.2f id=%d nat=%d type=%d %s: e=%.2f a=%.2f (asym %.2f) r=%.2f pwr=%.2f (tail %d fin %d/%d wing %d/%d engine %d) alt %d m, %.0f m over %s, %s %.1f km\n",
		bdg_simtime_cs * 0.01, int(ac->uniqueID.count), int(ac->nationality), int(ac->classtype->visible), why, double(u.e), double(u.a), double(u.asym), double(u.r), double(u.pwr),
		u.tail, u.finl, u.finr, u.lwo, u.rwo, u.eng, int(ac->World.Y / 100), double(agl), sea ? "SEA" : "LAND", hwhat, double(hkm));
	if (lvl == 1)
	{	e->plan = CDP_HOME; e->tx = hx; e->tz = hz; e->gmin = 9.f; e->gmax = -9.f;
		if (pan >= 0) bob_fai_cd_set(ac, CDP_HOME, hx * 0.01, hz * 0.01);
		else if (mc == AUTO_COMBAT && ac->ai.manoeuvre != MANOEUVRE_GOHOME && ac->ai.manoeuvre != MANOEUVRE_BAILOUT) { ac->ai.manoeuvre = MANOEUVRE_GOHOME; ac->ai.ManStep = PHASE0; }
		if (tr) fprintf(stderr, "[ai-ctrl-damage] t=%.2f id=%d decision RUN FOR HOME (%s), heading %.0f deg, over %s; flown by %s\n", bdg_simtime_cs * 0.01, int(ac->uniqueID.count), hwhat,
			fmod(atan2(hx - ac->World.X, hz - ac->World.Z) * 57.29578 + 360.0, 360.0), sea ? "sea" : "land", pan >= 0 ? "the fighter AI (detuned laws)" : "the game (MANOEUVRE_GOHOME)");
		return; }
	/* lvl 3 (engine dead, controls answer) over land: a forced landing */
	if (lvl == 3 && !sea) { bob_cd_glide(ac, e, "FORCED LANDING over land: engine dead, the controls answer", agl); return; }
	/* lvl 2: bail out, over land if he can get there */
	if (!sea) { if (agl >= 150.f) bob_cd_bail_now(ac, e, "over LAND", agl);
		else { e->plan = CDP_DITCH; if (tr) fprintf(stderr, "[ai-ctrl-damage] t=%.2f id=%d decision FORCED LANDING over land: %.0f m is too low to bail out\n", bdg_simtime_cs * 0.01, int(ac->uniqueID.count), double(agl));
			ac->BreakForm(); Manual_Pilot.DeathSequenceOverrideDiary(ac, AUTO_DEATHGLIDE); bob_fai_cd_set(ac, 0, 0, 0); }
		return; }
	const bool canfly = u.e > 0.f && pan >= 0 && e->plan != CDP_LAND && strncmp(why, "cannot hold", 11) != 0;	/* pitch control left, flown by the fighter AI */
	const float reach = canfly ? (u.pwr > 0.3f ? 25.f : agl * 8.f / 1000.f) : 0.f;	/* with power ~25 km; gliding 8:1 */
	double lx = 0, lz = 0; float dkm = 0.f;
	bool ownSide = false;
	if (reach >= 1.f && bob_cd_land_near(ac, reach, lx, lz, dkm, hx, hz, &ownSide))
	{	e->plan = CDP_LAND; e->tx = lx; e->tz = lz; e->since = 0.f; e->nwin = 0; memset(e->winbad, 0, sizeof e->winbad); e->gmin = 9.f; e->gmax = -9.f;
		bob_fai_cd_set(ac, CDP_LAND, lx * 0.01, lz * 0.01);
		if (tr) fprintf(stderr, "[ai-ctrl-damage] t=%.2f id=%d decision STEER FOR LAND then %s: over SEA, %s land %.0f km away (reach %.0f km), heading %.0f deg\n", bdg_simtime_cs * 0.01,
			int(ac->uniqueID.count), lvl == 3 ? "force-land" : "bail out", ownSide ? "his own side's" : "the enemy's (no own coast in reach)", double(dkm), double(reach), fmod(atan2(lx - ac->World.X, lz - ac->World.Z) * 57.29578 + 360.0, 360.0));
		return; }
	/* CTRLMERGE-1220 (history): no land within reach over the sea. A Luftwaffe pilot who can still hold the aircraft (pitch >= 40 %)
	   makes a controlled water landing (Galland's advice of 1940: the dinghy and the sea dye every German aircraft carried, the
	   Seenotdienst's floatplanes); an RAF pilot abandons it by parachute (the pilot's notes: "if possible abandon the aircraft by
	   parachute" -- the Spitfire's and Hurricane's ditching was poor, and they carried a life jacket, no dinghy) */
	if (ac->nationality == NAT_LUF && canfly && u.e >= 0.4f) { bob_cd_glide(ac, e, "WATER LANDING (Luftwaffe: dinghy and sea dye, the Seenotdienst)", agl); return; }
	if (agl >= 150.f) { if (tr) fprintf(stderr, "[ai-ctrl-damage] t=%.2f id=%d no land within reach (%.0f km): bail out over the sea\n", bdg_simtime_cs * 0.01, int(ac->uniqueID.count), double(reach));
		bob_fai_cd_set(ac, 0, 0, 0); bob_cd_bail_now(ac, e, "over SEA (no land within reach)", agl); }
	else { e->plan = CDP_DITCH; if (tr) fprintf(stderr, "[ai-ctrl-damage] t=%.2f id=%d decision DITCH: over the sea at %.0f m, too low to bail out\n", bdg_simtime_cs * 0.01, int(ac->uniqueID.count), double(agl));
		ac->BreakForm(); Manual_Pilot.DeathSequenceOverrideDiary(ac, AUTO_DEATHGLIDE); bob_fai_cd_set(ac, 0, 0, 0); } }
void bob_ctrldmg_tick_all(int dt_cs, MobileItemPtr head)
{	if (!bob_cd_on() && !bob_cd_tr() && !getenv("BOB_TEST_CTRLDMG")) return;
	for (AirStrucPtr ac = AirStrucPtr(head); ac; ac = AirStrucPtr(ac->nextmobile)) bob_cd_tick_ac(ac, dt_cs); }

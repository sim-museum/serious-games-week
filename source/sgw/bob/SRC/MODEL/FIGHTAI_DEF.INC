/* FIGHTER-AI-1 s3: the reference's defensive and evasive manoeuvres, one case per state number (see FIGHTAI.CPP).
   Included inside namespace fai, before one_tick. defence_case() flies state p.man for one 30 ms tick and returns false
   when it does not know the state (the caller pops it). danger may be NULL.
   Not ported (no equivalent here): voice calls, autopilot stabiliser flags, flaps and gear, formation (wingman), the control
   shake and "full pants" natives, elevator trim, constant-power / constant-speed throttle modes (speed_control gives full power
   for the modes 4 and 7), bail-out (bail-out not ported). "Danger aggressiveness" is read from p.danger. */

enum
{	DS_BREAK_ROLL = 7, DS_CLIMB_TURN = 8, DS_ROLL_PULL_DIVE = 13, DS_TURN_AWAY = 15, DS_LOOP = 16, DS_LOOP_CHOOSE = 17,
	DS_HALF_LOOP_ROLLOUT = 18, DS_ROLL_INVERTED_PULL = 19, DS_ACCEL_LEVEL = 22, DS_ZOOM_PUSHOVER = 28, DS_HIGH_ALPHA_TURN = 29,
	DS_TURN_THEN_HALF_LOOP = 30, DS_TURN_THEN_ROLL_PULL = 31, DS_ROLL_PULL_JINK = 32, DS_ROLL_PULL_OVER_TOP = 33,
	DS_ROLLING_DIVE_AWAY = 34, DS_AILERON_ROLL = 35, DS_PULLUP_SPIRAL = 36, DS_PULLUP_ROLL = 37, DS_LOW_RECOVER = 38,
	DS_LEVEL_ACCEL_RUDDER = 39, DS_ROLL_DIVE_HALF_LOOP = 41, DS_GAIN_ROLL_PULL = 42, DS_RUDDER_WEAVE = 56,
	DS_LOW_WEAVE = 58, DS_RANDOM_JINK = 67, DS_HARD_TURN = 77, DS_STALL_TURN = 83, DS_ROLL_DIVE_ALT = 85,
	DS_STALL_FALL = 87, DS_HARD_BREAK = 95, DS_LEVEL_HOLD = 96, DS_PURSUE_CLOSE = 101 };

/* the extra per-pilot fields of the reference (submaneuver, direction and so on); kept stale between uses like the reference */
struct DefState
{	int sub, lastMan, tmpi; double lastMn, dir, sinKren, dA, bank, desiredAlt, errorAlt, oldError, raAil, raRud, raElev;
	DefState() : sub(0), lastMan(-1), tmpi(0), lastMn(0.0), dir(0.0), sinKren(0.0), dA(0.0), bank(0.0), desiredAlt(0.0), errorAlt(0.0),
		oldError(0.0), raAil(0.0), raRud(0.0), raElev(0.0) {} };
static std::map<int, DefState> g_ds;

static double d_vmax(AirStrucPtr me) { return me->classtype->maxvel * 0.1; }
static double d_vmin(AirStrucPtr me) { return me->classtype->minvel * 0.1; }
static double d_aos(AirStrucPtr me)	/* side slip: + = the flight path to the left of the nose */
{	const V3 v = to_body(body_of(me), vel_of(me)); return R2D * atan2(v.y, v.x); }
static double d_maxg(const Pilot& p) { return 3.5 + 0.5 * p.Skill; }
static double d_turn_z(AirStrucPtr a)	/* his turn rate about the world vertical (reference sense), from his body rates */
{	const Body b = body_of(a); const V3 w = wref(a); return b.f.z * w.x + (-b.r.z) * w.y + b.u.z * w.z; }
static double d_sgn(double v, double pos, double neg) { return v > 0.0 ? pos : neg; }
/* the pull used by the loops: raise the elevator while under the load, alpha and stick limits, else relax it */
static void d_pull(Pilot& p, AirStrucPtr me, double maxAOA, double lim, double up, double dn, double dt)
{	const bool ok = !(overload(me) > d_maxg(p)) && !(aoa_deg(me) > maxAOA) && !(p.elev > lim);
	if (ok) p.elev += up * dt; else p.elev -= dn * dt; }
/* a point in the level heading frame (forward, left, up), as an aim in the body frame */
static V3 d_level_aim(AirStrucPtr me, double fwd, double left, double up)
{	const Body b = body_of(me); const V3 hdg = unit(v3(b.f.x, b.f.y, 0.0)), hl = v3(-hdg.y, hdg.x, 0.0);
	return unit(to_body(b, add(add(mul(hdg, fwd), mul(hl, left)), v3(0, 0, up)))); }
/* a long turn toward a point, full power */
static void d_set_turn(Pilot& p, AirStrucPtr me, double fwd, double left, double up)
{	p.speedMode = 11; far_turn(p, me, d_level_aim(me, fwd, left, up), 10.0); }
/* the soft pursuit steering */
static void d_turn_baby(Pilot& p, AirStrucPtr me, V3 Ve, double dt, double slew)
{	if (Ve.x < 0.01) Ve.x = 0.01;
	if (p.sub_count == 0) p.oldVe = Ve;
	const V3 W = wref(me);
	p.rud = -3.0 * atan2(Ve.y, Ve.x) + 0.05 * (Ve.y - p.oldVe.y);
	const double e = 10.0 * atan2(Ve.z, Ve.x) + 6.0 * (Ve.z - p.oldVe.z);
	p.ail = -3.0 * atan2(Ve.y, Ve.x) - 0.006 * bank_deg(me) + 0.3 * W.x;
	if (fabs(p.elev - e) < slew * dt) p.elev = e; else if (p.elev < e) p.elev += slew * dt; else p.elev -= 0.2 * slew * dt;
	/* the control shake is not ported */
	p.oldVe = Ve; }

static bool d_run(Pilot& p, AirStrucPtr me, AirStrucPtr danger, double dt, DefState& st)
{	const double kren = bank_deg(me), tang = pitch_deg(me), alt = agl(me), spd = speed(me), vz = vel_of(me).z;
	const double Vmax = d_vmax(me), Vmin = d_vmin(me), aos = d_aos(me), maxG = d_maxg(p);
	const double aoa = aoa_deg(me), crit = aoa_crit_deg(me), ov = overload(me);
	const V3 W = wref(me);
	double maxAOA = vz > 0.0 ? 7.0 : 12.0;	/* the states below use their own value where they differ */
	switch (p.man)
	{
	case DS_BREAK_ROLL:	/* a flat roll-and-yaw break (formation call not ported) */
	{	p.speedMode = 9;
		if (!(W.x <= 0.0)) { p.ail = 1.0; p.rud = -1.0; } else { p.ail = -1.0; p.rud = 1.0; }
		const double k = bank_deg(me);
		if (k > -90.0 && k < 90.0) { const double f = 0.01111 * (90.0 - fabs(k)); p.elev = -0.08 * f * (tang - 3.0); }
		else { const double f = 0.01111 * (fabs(k) - 90.0); p.elev = 0.08 * f * (tang - 3.0); }
		if (spd < (1.0 + 0.7 / double(1 + p.flying)) * Vmin) pop(p);
		if (p.mn_time > 2.2 + double(p.courage) / 2.0) pop(p);
		if (danger)
		{	std::map<int, Pilot>::iterator di = g_p.find(int(danger->uniqueID.count));
			if (di != g_p.end() && di->second.tgt == int(me->uniqueID.count)
			    && len(sub(pos_of(danger), pos_of(me))) > 400.0 + p.rng.u(0.0, 250.0)) pop(p); }
		return true; }
	case DS_CLIMB_TURN:	/* a shallow climbing turn, nose 10 m up per 100 m, a little into the low wing */
	{	p.speedMode = 6;
		const V3 Ve = d_level_aim(me, 100.0, kren > 0.0 ? -8.0 : 8.0, 10.0);
		far_turn(p, me, Ve, 4.0);
		if ((alt > 250.0 && p.mn_time > 8.0) || p.mn_time > 120.0) pop(p);
		return true; }
	case DS_ROLL_PULL_DIVE:	/* roll inverted, pull down; or with the fighter flag off just ease into a dive */
	case DS_ROLL_DIVE_ALT:
	{	const bool alt85 = (p.man == DS_ROLL_DIVE_ALT);
		if (p.first) st.sub = 0;
		switch (st.sub)
		{	case 0:
			{	double d = kren - 180.0; if (d < -180.0) d += 360.0;
				p.ail = -0.04 * d;
				if (p.mn_time > 3.0 || fabs(kren) > 175.0 - 5.0 * p.Skill) st.sub++;
				break; }
			case 1:
			{	double d = kren - 180.0; if (d < -180.0) d += 360.0;
				p.ail = -0.04 * d; p.rud = -0.1 * aos;
				p.speedMode = alt85 ? 11 : 8;
				if (tang > (alt85 ? -88.0 : -45.0) && ov < maxG) p.elev += 1.5 * dt; else p.elev -= 0.5 * dt;
				if (tang < (alt85 ? -87.0 : -44.0)) st.sub++;
				if (alt < -5.0 * vz || p.mn_time > 5.0) pop(p);
				break; }
			case 2:
			{	p.speedMode = alt85 ? 11 : 8; p.ail = -0.04 * kren;
				double d = -(vz / (fabs(spd) + 1.0) + 0.707); if (d < -0.75) d = -0.75;
				p.elev = p.elev * 0.9 + d * 0.1 + 0.5 * W.y;
				if (alt < -5.0 * vz || p.mn_time > 5.0) pop(p);
				break; } }
		if (alt < 200.0) pop(p);
		return true; }
	case DS_TURN_AWAY:	/* a 1000 m turn away to the low-wing side, 80 m and 200 m up (formation not ported) */
		if (p.first && spd < 0.35 * (Vmin + Vmax)) { pop(p); return true; }
		if (!(kren > 0.0)) d_set_turn(p, me, 1000.0, 80.0, 200.0); else d_set_turn(p, me, 1000.0, -80.0, 200.0);
		if ((alt > 500.0 && p.mn_time > 12.0) || p.danger > 0.7) pop(p);
		return true;
	case DS_LOOP:	/* wings level, pull up over the top, down to 60 deg nose low, recover */
		if (p.first)
		{	p.speedMode = 6;
			if (spd < 0.75 * Vmax) { push_cur(p); push_m(p, DS_ACCEL_LEVEL); pop(p); return true; }
			st.sub = 0; }
		maxAOA = vz > 0.0 ? 7.0 : 12.0;
		switch (st.sub)
		{	case 0:
				p.elev = 0.05; p.ail = -0.04 * kren; p.rud = -0.1 * aos;
				if (fabs(kren) < 2.0) st.sub++;
				break;
			case 1:
				p.ail = -0.04 * kren; p.rud = -0.1 * aos;
				d_pull(p, me, maxAOA, 0.5, 0.4, 0.4, dt);
				if (tang > 80.0) st.sub++;
				if (spd < Vmin * 1.5) pop(p);
				break;
			case 2:
				p.rud = -0.1 * aos * (spd > 300.0 ? 1.0 : 0.0);
				d_pull(p, me, maxAOA, 1.0, 0.4, 0.4, dt);
				if (tang < 0.0) st.sub++;
				break;
			case 3:
				p.rud = -0.1 * aos * (spd > 300.0 ? 1.0 : 0.0);
				d_pull(p, me, maxAOA, 1.0, 0.2, 0.2, dt);
				if (tang < -60.0) st.sub++;
				break;
			case 4:
				if (tang > -45.0) { p.ail = -0.04 * kren; maxAOA = 3.5; }
				p.rud = -0.1 * aos;
				d_pull(p, me, maxAOA, 0.5, 0.4, 1.0, dt);
				if (tang > 3.0 || vz > 0.0) pop(p);
				break; }
		return true;
	case DS_LOOP_CHOOSE:	/* above 1000 m with speed: climbing half loop then roll-out; else accelerate level */
		if (!p.first) pop(p);
		else if (!(alt < 1000.0))
		{	if (!(spd < Vmin * 1.2)) { push_m(p, 18); push_m(p, 19); pop(p); }
			else { push_cur(p); push_m(p, DS_ACCEL_LEVEL); pop(p); } }
		else pop(p);
		return true;
	case DS_HALF_LOOP_ROLLOUT:	/* pull up to the vertical and over, then roll level */
		if (p.first)
		{	if (spd < Vmax * 0.75) { push_cur(p); push_m(p, DS_ACCEL_LEVEL); pop(p); return true; }
			st.sub = 0; p.speedMode = 6; }
		maxAOA = vz > 0.0 ? 7.0 : 12.0;
		switch (st.sub)
		{	case 0:
				p.ail = -0.04 * kren; p.rud = -0.1 * aos;
				if (fabs(kren) < 2.0) st.sub++;
				break;
			case 1:
				p.ail = -0.04 * kren; p.rud = -0.1 * aos;
				d_pull(p, me, maxAOA, 1.0, 0.8, 0.4, dt);
				if (tang > 80.0) st.sub++;
				if (spd < Vmin * 1.5) pop(p);
				break;
			case 2:
				p.rud = -0.1 * aos * (spd > 300.0 ? 1.0 : 0.0);
				d_pull(p, me, maxAOA, 1.0, 0.4, 0.4, dt);
				if (tang < 12.0) st.sub++;
				break;
			case 3:
				if (fabs(kren) < 60.0) p.elev = 0.05;
				p.ail = -0.04 * kren; p.rud = -0.1 * aos;
				if (fabs(kren) < 30.0) st.sub++;
				break;
			case 4:
				pop(p);
				break; }
		return true;
	case DS_ROLL_INVERTED_PULL:	/* roll inverted and pull through (a split dive) */
		if (p.first)
		{	if (alt < 1000.0) { pop(p); return true; }
			st.sub = 0; }
		maxAOA = vz > 0.0 ? 7.0 : 12.0;
		switch (st.sub)
		{	case 0:
				p.elev = 0.05; p.ail = 0.04 * (!(kren > 0.0) ? -180.0 + kren : 180.0 - kren); p.rud = -0.1 * aos;
				if (fabs(kren) > 178.0) st.sub++;
				break;
			case 1:
				p.speedMode = 7;	/* half power not ported */
				p.ail = 0.0; p.rud = -0.1 * aos;
				d_pull(p, me, maxAOA, 1.0, 1.2, 0.2, dt);
				if (tang < -60.0) st.sub++;
				break;
			case 2:
				if (tang > -45.0) { p.ail = -0.04 * kren; p.speedMode = 11; maxAOA = 7.0; }
				p.rud = -0.1 * aos;
				d_pull(p, me, maxAOA, 0.5, 0.4, 0.8, dt);
				if (tang > aoa - 1.0 || vz > 0.0) pop(p);
				break; }
		return true;
	case DS_ACCEL_LEVEL:	/* wings level, nose 5 deg down, full power */
		p.speedMode = 11; p.ail = -0.04 * kren; p.elev = -0.04 * (tang + 5.0); p.rud = 0.0;
		if (spd > Vmax || p.mn_time > 30.0) pop(p);
		return true;
	case DS_ZOOM_PUSHOVER:	/* a pull up to a steep climb, then a push over to 45 deg nose low, 3 s */
		if (p.first)
		{	st.dir = p.rng.u(-25.0, 25.0); p.speedMode = 6; p.rud = p.rng.u(-0.22, 0.22); st.sub = 0;
			if (spd < Vmin * 1.5) pop(p); }
		p.ail = -0.04 * (kren - st.dir);
		switch (st.sub)
		{	case 0:
				maxAOA = 12.0 + 1.0 * p.Skill;
				if (!(aoa > maxAOA) && !(p.elev > 1.0)) p.elev += 3.3 * dt; else p.elev -= 0.6 * dt;
				if (tang > 40.0 + 5.1 * p.Skill) st.sub++;
				break;
			case 1:
				st.dir = p.rng.u(-25.0, 25.0); p.rud = p.rng.u(-0.75, 0.75); st.sub++;
				/* fall through */
			case 2:
				maxAOA = 12.0 + 5.0 * p.Skill;
				if (!(aoa < -maxAOA) && !(p.elev < -1.0)) p.elev -= 3.3 * dt; else p.elev += 0.6 * dt;
				if (tang < -45.0) pop(p);
				break; }
		if (p.mn_time > 3.0) pop(p);
		return true;
	case DS_HIGH_ALPHA_TURN:	/* near-stall turn: stick back, bank to the way he turns, 10 s */
	{	if (p.first) { p.speedMode = 9; p.sub_count = 0; }	/* the flap setting is not ported */
		if (!danger) pop(p);
		else
		{	if (p.sub_count == 0)
			{	if (!(d_turn_z(danger) > 0.0)) st.sinKren = p.rng.u(60.0, 90.0); else st.sinKren = -p.rng.u(60.0, 90.0); }
			const double dE = (energy(me) - energy(danger)) * 0.1019;
			const V3 dd = sub(pos_of(danger), pos_of(me));
			if (!(dot(dd, dd) < 5000.0) && !(dE < -200.0)) p.speedMode = 9; else p.speedMode = 8; }
		p.ail = -0.08 * (kren + st.sinKren); p.elev = 0.9; p.rud = 0.0;
		/* the control shake is not ported */
		p.sub_count++; if (p.sub_count > 15) p.sub_count = 0;
		if (p.mn_time > 10.0) pop(p);
		return true; }
	case DS_TURN_THEN_HALF_LOOP: push_m(p, M_TURN); push_m(p, 18); pop(p); return true;
	case DS_TURN_THEN_ROLL_PULL: push_m(p, M_TURN); push_m(p, 19); pop(p); return true;
	case DS_ROLL_PULL_JINK:	/* roll inverted and pull, then nose-low roll to a random bank and pull up again */
	{	/* bail-out not ported (it applied only to aircraft without the manoeuvre capability) */
		if (p.first) { p.speedMode = 6; st.sub = 0; st.dir = 178.0 - p.rng.u(0.0, 8.0) * p.Skill; }
		maxAOA = vz > 0.0 ? 14.0 : 24.0;
		V3 Ve = v3(0, 0, 0), Vpl = v3(1, 0, 0); double dist = 0.0;
		if (danger)
		{	const Body b = body_of(me); Ve = to_body(b, sub(pos_of(danger), pos_of(me))); dist = len(Ve);
			Vpl = unit(to_body(b, vel_of(danger))); }
		switch (st.sub)
		{	case 0:
			{	double d = kren - 180.0; if (d < -180.0) d += 360.0;
				d = -0.08 * d; p.ail = d; p.rud = d_sgn(d, 1.0, -1.0); p.elev = 0.011111111 * fabs(kren);
				if (p.mn_time > 2.0 || fabs(kren) > st.dir)
				{	st.sub++; p.rud = p.rng.u(-0.5, 0.5); st.dir = p.rng.u(-60.0, -30.0); p.mn_time = 0.5; }
				break; }
			case 1:
			{	double d = kren - 180.0; if (d < -180.0) d += 360.0;
				p.ail = -0.04 * d;
				if (tang > st.dir + 5.0 && ov < maxG && aoa < maxAOA) { if (p.elev < 0.0) p.elev = 0.0; p.elev += 1.0 * dt; }
				else { if (p.elev > 0.0) p.elev = 0.0; p.elev -= 1.0 * dt; }
				if (p.mn_time > 2.0 && tang < st.dir + 20.0) st.sub++;
				if (danger)
				{	if (p.Skill >= 2 && tang < -30.0 && Vpl.x > 0.9986295) st.sub++;
					if (p.Skill >= 3 && fabs(tang) > 145.0 && fabs(pitch_deg(danger)) > 135.0 && dist < 400.0) st.sub++; }
				break; }
			case 2:
				st.dir = p.rng.u(-60.0, 60.0); p.speedMode = 6; st.sub++;
				/* fall through */
			case 3:
			{	const double d = kren - st.dir;
				p.ail = -0.04 * d; p.rud = d_sgn(d, 1.0, -1.0); p.elev = 0.5;
				if (fabs(d) < 4.0 + 3.0 * p.Skill) st.sub++;
				break; }
			case 4:
				st.dir = st.dir * p.rng.u(0.5, 1.0); p.speedMode = 6; st.sub++;
				/* fall through */
			case 5:
			{	const double d = kren - st.dir;
				p.ail = -0.04 * d; p.rud = -0.1 * aos;
				if (!(ov > maxG) && !(aoa > maxAOA) && !(p.elev > 1.0) && !(tang > 40.0)) p.elev += 1.6 * dt; else p.elev -= 0.8 * dt;
				if (tang > 80.0 || p.mn_time > 4.0 || spd < Vmin * 1.5) pop(p);
				if (danger && (Ve.z < -1.0 || dist > 600.0 || Vpl.x < 0.78801)) pop(p);
				break; } }
		if (alt < -7.0 * vz) pop(p);
		return true; }
	case DS_ROLL_PULL_OVER_TOP:	/* roll to a bank 107-160 deg either way, pull through nose-low */
		if (p.first)
		{	if (alt < 1000.0) { pop(p); return true; }
			st.sub = 0; { const bool pos = p.rng.i(0, 1) == 1; st.dir = (pos ? 1.0 : -1.0) * p.rng.u(107.0, 160.0); } }
		maxAOA = vz > 0.0 ? 14.0 : 24.0;
		switch (st.sub)
		{	case 0:
			{	if (!(fabs(kren) < 45.0))
				{	if (!(ov > maxG) && !(aoa > maxAOA) && !(p.elev > 1.0)) p.elev += 1.2 * dt; else p.elev -= 0.2 * dt; }
				else p.elev = 0.0055555557 * fabs(kren);
				const double d = kren - st.dir; p.ail = -0.04 * d; p.rud = -0.1 * aos;
				if (fabs(d) < 4.0 + 1.0 * p.Skill) st.sub++;
				break; }
			case 1:
				p.speedMode = 7;	/* half power not ported */
				p.ail = 0.0; p.rud = -0.1 * aos;
				d_pull(p, me, maxAOA, 1.0, 1.2, 0.2, dt);
				if (tang < -60.0) st.sub++;
				break;
			case 2:
				if (tang > -45.0) { p.ail = -0.04 * kren; p.speedMode = 9; maxAOA = 7.0; }
				p.rud = -0.1 * aos;
				d_pull(p, me, maxAOA, 1.0, 0.4, 0.8, dt);
				if (tang > aoa - 10.0 || vz > -1.0) pop(p);
				break; }
		if (alt < -7.0 * vz) pop(p);
		return true;
	case DS_ROLLING_DIVE_AWAY:	/* a rolling dive away: bank 35 deg, full forward stick, 4 s */
		if (p.first)
		{	if (alt < 500.0) { pop(p); return true; }
			st.dir = tang; p.speedMode = 9; }
		{	const double d = kren - (!(kren > 0.0) ? -35.0 : 35.0);
			p.ail = -0.04 * d; p.rud = !(kren > 0.0) ? -1.0 : 1.0; p.elev = -1.0;
			if (st.dir > tang + 45.0 || tang < -60.0 || p.mn_time > 4.0) pop(p); }
		return true;
	case DS_AILERON_ROLL:	/* a full-aileron roll through the inverted, nose held near the horizon */
	{	if (p.first) { st.dir = kren; st.sub = !(kren > 0.0) ? -1 : 1; st.tmpi = 0; p.speedMode = 9; }
		p.ail = 1.0 * double(st.sub); p.rud = 0.0 * double(st.sub);
		const double k = kren;
		if (k > -90.0 && k < 90.0) { const double f = 0.01111 * (90.0 - fabs(k)); p.elev = -0.08 * f * (tang - 3.0); }
		else { const double f = 0.01111 * (90.0 - fabs(k)); p.elev = 0.08 * f * (tang - 3.0); }
		if (kren * st.dir < 0.0) st.tmpi = 1;
		if ((st.tmpi == 1 && (st.sub <= 0 ? kren < st.dir : kren > st.dir)) || p.mn_time > 17.5) pop(p);
		return true; }
	case DS_PULLUP_SPIRAL:	/* a pull-up then a spiral (36) or a roll (37) */
	case DS_PULLUP_ROLL:
		if (p.first)
		{	if (spd < Vmax * 0.5) { pop(p); return true; }
			st.sub = 0; st.dir = p.rng.u(-30.0, 80.0); p.speedMode = 9; }
		maxAOA = vz > 0.0 ? 14.0 : 24.0;
		switch (st.sub)
		{	case 0:
				p.ail = -0.04 * kren; p.rud = -0.1 * aos;
				if (fabs(kren) < 45.0) st.sub++;
				break;
			case 1:
				p.ail = 0.0;
				d_pull(p, me, maxAOA, 1.0, 0.8, 0.4, dt);
				if (tang > st.dir) st.sub++;
				if (spd < Vmin * 1.25) pop(p);
				break;
			case 2:
				push_m(p, p.man != DS_PULLUP_SPIRAL ? DS_AILERON_ROLL : DS_BREAK_ROLL); pop(p);
				break; }
		return true;
	case DS_LOW_RECOVER:	/* hold the speed 180 km/h-referenced nose attitude with the rudder against the bank, 3.5 s */
	{	if (p.first) p.rud = kren > 0.0 ? 1.0 : -1.0;
		p.ail = p.ail + -0.02 * kren; if (p.ail > 0.1) p.ail = 0.1; if (p.ail < -0.1) p.ail = -0.1;
		p.elev = (spd * 3.6 - 180.0 - tang * 10.0 - vz * 5.0) * 0.004;
		if (p.mn_time > 3.5) pop(p);
		return true; }
	case DS_LEVEL_ACCEL_RUDDER:	/* wings level, nose 10 deg down, a rudder kick, full power, 7 s */
		p.speedMode = 6; p.ail = -0.04 * kren; p.elev = -0.04 * (tang + 10.0);
		if (!(p.rud > 0.1)) { if (!(p.rud < -0.1)) p.rud = !(kren > 0.0) ? -1.0 : 1.0; else p.rud = -0.8; }
		else p.rud = 0.8;
		if (spd > Vmax || p.mn_time > 7.0) pop(p);
		return true;
	case DS_ROLL_DIVE_HALF_LOOP: push_m(p, 13); push_m(p, 18); pop(p); return true;
	case DS_GAIN_ROLL_PULL: push_m(p, 19); push_m(p, M_GAIN); pop(p); return true;
	case DS_RUDDER_WEAVE:	/* a hard pull with the rudder swinging the nose about, alternating sides */
	{	if (p.first) { st.sub = p.rng.i(0, 1); st.dir = p.rng.u(-20.0, -10.0); }
		p.ail = -0.08 * (kren - st.dir);
		const double cl = fabs(cos(kren / R2D)); const double lim = 1.0 / cl;
		maxAOA = 10.0 + 2.0 * p.Skill;
		switch (st.sub)
		{	case 0:
				if (!(ov > lim) && !(aoa > maxAOA) && !(p.elev > 1.0)) p.elev += 0.4 * dt; else p.elev -= 0.2 * dt;
				p.rud = -1.0 * sin((kren + 55.0) / R2D);
				if (p.mn_time > 1.5) st.sub++;
				break;
			case 1:
				st.dir = p.rng.u(10.0, 20.0); st.sub++;
				/* fall through */
			case 2:
				if (!(ov > lim) && !(aoa > maxAOA) && !(p.elev > 1.0)) p.elev += 0.4 * dt; else p.elev -= 0.2 * dt;
				p.rud = 1.0 * sin((kren - 55.0) / R2D);
				if (p.mn_time > 4.5) st.sub++;
				break;
			case 3:
				st.dir = p.rng.u(-20.0, -10.0); st.sub++;
				/* fall through */
			case 4:
				if (!(ov > lim) && !(aoa > maxAOA) && !(p.elev > 1.0)) p.elev += 0.4 * dt; else p.elev -= 0.2 * dt;
				p.rud = -1.0 * sin((kren + 55.0) / R2D);
				if (p.mn_time > 6.0) pop(p);
				break; }
		return true; }
	case DS_LOW_WEAVE:	/* a low-level weave: small bank changes, a shallow descent held, 20 s */
	{	p.speedMode = 11;
		if (p.first) { st.sub = p.rng.i(0, 1); st.dir = p.rng.u(-5.0, -1.0); }
		p.ail = -0.08 * (kren - st.dir);
		if (st.sub == 0) st.dir = p.rng.u(-5.0, -1.0); else if (st.sub == 1) st.dir = p.rng.u(1.0, 5.0);
		if (p.sub_count > 150) { st.sub = p.rng.i(0, 1); p.sub_count = 0; }
		if (!(alt > 50.0)) p.elev = -0.04 * (tang + 5.0);
		else
		{	double d = -(vz / (fabs(spd) + 1.0) + 0.37); if (d < -0.075) d = -0.075;
			p.elev = p.elev * 0.9 + d * 0.1 + 0.25 * W.y; }
		p.rud = 0.0; p.sub_count++;
		if (p.mn_time > 20.0) pop(p);
		return true; }
	case DS_RANDOM_JINK:	/* random aileron, rudder and elevator pushes scaled by his closeness, 30 s */
	{	if (p.first) { p.sub_count = 0; p.speedMode = 11; }
		if (!danger) pop(p);
		else
		{	double c = 700.0 - len(sub(pos_of(danger), pos_of(me))); if (c < 0.0) c = 0.0; c *= 0.00143;
			const double k = kren;
			if (p.sub_count == 0 || p.first)
			{	if (!(st.raAil < 0.0)) st.raAil = c * p.rng.u(-1.0, -0.6); else st.raAil = c * p.rng.u(0.6, 1.0);
				st.raRud = c * p.rng.u(-0.5, 0.5); st.raElev = c * p.rng.u(-0.8, 0.8); }
			p.ail = 0.9 * p.ail + 0.1 * st.raAil;
			p.rud = 0.95 * p.rud + 0.05 * st.raRud;
			if (k > -90.0 && k < 90.0) p.elev = -0.04 * (tang + 5.0); else p.elev = 0.05 * (tang + 5.0);
			p.elev = p.elev + 0.1 * st.raElev;
			p.sub_count++;
			if (double(p.sub_count) >= 80.0 * (1.5 - c) && k > -70.0 && k < 70.0) p.sub_count = 0;
			if (p.mn_time > 30.0) pop(p); }
		return true; }
	case DS_HARD_TURN:	/* a hard banked turn holding height, 20 s, then the close pursuit */
	{	const double dk = kren;
		switch (st.sub)
		{	case 0:
				st.desiredAlt = pos_of(me).z;
				if (danger) st.bank = to_body(body_of(me), sub(pos_of(danger), pos_of(me))).y < 0.0 ? 72.0 : 288.0;	/* the BFM texts: break into the attacker */
				else st.bank = p.rng.i(0, 100) <= 50 ? 288.0 : 72.0;
				st.sub++;
				break;
			case 1:
			{	const int r = p.rng.i(0, 100);
				if (r >= 30) p.speedMode = 11;
				else { p.rng.u(0.4, 0.8); p.speedMode = 6; }	/* the constant-speed mode is not ported; the draw is kept */
				st.sub++;
				break; }
			case 2:
			{	const double e = pos_of(me).z - st.desiredAlt;
				st.errorAlt = e - st.oldError; st.oldError = e;
				if (ov < 2.5 + 1.0 / fabs(cos(dk / R2D)) && aoa < crit * 0.95) p.elev = 1.0; else p.elev -= 0.1 * dt;
				if (!(e > 0.0))
				{	if (e < 0.0)
					{	if (!(st.errorAlt < 0.0)) { if (st.errorAlt > 0.0) { if (!(st.bank > 180.0)) st.bank += 0.4; else st.bank -= 0.4; } }
						else if (!(st.bank > 180.0)) st.bank -= 0.5; else st.bank += 0.5; } }
				else if (!(st.errorAlt > 0.0))
				{	if (st.errorAlt < 0.0) { if (!(st.bank > 180.0)) st.bank -= 0.4; else st.bank += 0.4; } }
				else if (!(st.bank > 180.0)) st.bank += 0.5; else st.bank -= 0.5;
				double d = dk - st.bank; if (d < -180.0) d += 360.0;
				p.ail = -0.01 * d; p.rud = -0.1 * aos;
				break; } }
		/* the control shake and the full-stick reaction to gunfire are not ported */
		if (aoa > crit) pop(p);
		if (p.mn_time > 20.0)
		{	p.mn_time = 0.0;
			if (p.danger < 0.8) push_m(p, DS_PURSUE_CLOSE);
			pop(p); }
		return true; }
	case DS_STALL_TURN:	/* full back stick at the stall, rudder against the bank, short */
	{	if (p.first || p.sub_count == 0)
		{	p.sub_count++; st.sub = !(kren > 0.0) ? -1 : 1; st.dir = p.rng.u(0.25, 4.7);
			if (!danger) p.speedMode = 8;
			else { const double dd = len(sub(pos_of(danger), pos_of(me))); p.speedMode = !(dd > 150.0) ? 9 : 8; }
			st.dA = kren; if (st.dA < 0.0) st.dA = -1.0; }
		p.rud = -1.0 * double(st.sub);
		if (!(aoa < crit * 0.8)) p.elev -= 0.1 * dt; else p.elev = 1.0;
		p.ail = 0.5 + st.dA / (2.0 + p.mn_time);
		if (p.mn_time > st.dir || alt < 100.0) pop(p);
		return true; }
	case DS_STALL_FALL:	/* bank hard, stall-hold the stick back, then roll and push, random times */
	{	switch (st.sub)
		{	case 0:
				if (danger && p.sub_count == 0)
				{	if (!(d_turn_z(danger) > 0.0)) st.sinKren = p.rng.u(75.0, 90.0); else st.sinKren = -p.rng.u(75.0, 90.0); }
				p.speedMode = 8; p.ail = -0.2 * (kren + st.sinKren); p.sub_count++;
				if (p.sub_count > 16 + p.rng.i(0, 14)) { p.sub_count = 0; st.sub++; }
				break;
			case 1:
				p.sub_count++; p.ail = 0.0;
				if (!(aoa < crit * 0.8)) p.elev -= 0.02 * dt; else p.elev = 1.0;
				if (p.sub_count > 32) p.speedMode = 11;
				if (p.sub_count > 75 + p.rng.i(0, 30)) { st.sinKren = p.rng.u(-270.0, 90.0); p.sub_count = 0; st.sub++; }
				break;
			case 2:
				p.sub_count++; p.ail = -0.2 * (kren + st.sinKren); p.speedMode = 8; p.rud = p.ail * -1.0; p.elev = -1.0;
				if (p.sub_count > 18 + p.rng.i(0, 18)) { p.sub_count = 0; st.sub = 0; pop(p); }
				break; }
		return true; }
	case DS_HARD_BREAK:	/* a 70 deg banked pull held; then maybe a bail-out (not ported), a level hold or a pop */
	{	p.speedMode = 7;	/* 98 percent power not ported */
		double d = kren;
		if (ov < 1.0 / fabs(cos(d / R2D))) p.elev += 1.0 * dt;
		if (!(d > 0.0)) d -= 290.0; else d -= 70.0;
		if (d < -180.0) d += 360.0;
		p.ail = -0.015 * d; p.rud = -0.1 * aos;
		/* the hit-and-shake native is not ported */
		if (p.mn_time > (16.0 - double(p.subSkill)) * 0.125)
		{	if (p.subSkill <= 7 && p.rng.i(0, 1000) >= 50 - 3 * p.subSkill)
			{	if (p.rng.i(0, 1000) < 30 - 4 * p.subSkill || (p.rng.i(0, 100) < 20 && alt < 200.0))
					pop(p);	/* bail-out not ported: the state just ends */
				else if (p.rng.i(0, 1000) >= 50 - 3 * p.subSkill) pop(p);
				else { push_m(p, DS_LEVEL_HOLD); pop(p); } }
			else pop(p); }
		return true; }
	case DS_LEVEL_HOLD:	/* stick centred, wings and pitch level, then maybe a bail-out (not ported) */
		p.ail = -0.04 * kren; p.elev = -0.04 * tang; p.rud = 0.0;
		if (p.mn_time > (10.0 - double(p.subSkill)) * 0.5)
		{	p.rng.i(0, 1000);	/* the bail-out draw is kept; bail-out not ported */
			pop(p); }
		return true;
	case DS_PURSUE_CLOSE:	/* a gentle pursuit of the target at close range, then the gun attack */
	{	AirStrucPtr t = by_id(p.tgt);
		if (!t) { p.stack.clear(); pop(p); return true; }
		V3 Ve = sub(pos_of(t), pos_of(me));
		const double dE = (energy(t) - energy(me)) * 0.1019, dist = len(Ve);
		/* the friendly-in-the-line-of-fire check (lead shot block) has no equivalent: treated as clear */
		Ve = unit(to_body(body_of(me), Ve));
		if (!(Ve.x > 0.999))
		{	d_turn_baby(p, me, Ve, dt, double(2 * p.subSkill + 1));
			/* the flap schedule is not ported */
			if (Ve.x > 0.99 && dist <= p.convAI) { p.speedMode = 1; p.tail = int(t->uniqueID.count); p.tailOffV = v3(-p.convAI * 0.6, 0.0, 0.0); }
			else p.speedMode = 11;
			if ((p.mn_time > 30.0 && Ve.x < -0.5) || p.mn_time > 60.0 || dE > 150.0) { p.mn_time = 0.0; pop(p); } }
		else { fighter_vs_fighter(p, me, t, dt); set_man(p, M_ATTACK); }
		return true; }
	default: break; }
	return false; }

static bool defence_case(Pilot& p, AirStrucPtr me, AirStrucPtr danger, double dt)
{	DefState& st = g_ds[int(me->uniqueID.count)];
	const int man = p.man;
	/* a state entered anew starts with submaneuver 0 (the reference resets it on every change) */
	if (st.lastMan != man || p.mn_time < st.lastMn - 1e-9) st.sub = 0;
	const bool r = d_run(p, me, danger, dt, st);
	st.lastMan = (r && p.man == man) ? man : -1; st.lastMn = p.mn_time;
	return r; }

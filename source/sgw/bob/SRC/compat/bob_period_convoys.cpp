// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_convoys.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include <time.h>
#include <vector>
#include <unordered_map>
#include <string>

static const double BLOCK = 131072.0;
static const int    NCELL = 512;
static const double UNIT  = 5.0;
static const double PIECE = 16000.0;

static int period_ground_on(void)
{
	const char* e = getenv("BOB_PERIOD_GROUND");
	return (e && *e && atoi(e) == 0) ? 0 : 1;
}
static const char* resolve_roads_path(void)
{
	static int done = 0;
	static std::string path;
	if (!done) {
		done = 1;
		const char* p = getenv("BOB_PERIOD_ROADS");
		if (p && *p) path = p;
		else {
			const char* g = getenv("BOB_PERIOD_GROUND_FILE");
			std::string cand;
			if (g && *g) { cand = g; size_t s = cand.find_last_of('/'); cand = (s == std::string::npos ? std::string(".") : cand.substr(0, s)) + "/roads.json"; }
			else cand = "Landscap/roads.json";
			FILE* f = fopen(cand.c_str(), "rb");
			if (f) { fclose(f); path = cand; }
		}
	}
	return path.empty() ? NULL : path.c_str();
}

int bob_pc_enabled(void)
{
	static int on = -1;
	if (on < 0) {
		const char* c = getenv("BOB_PERIOD_CONVOYS");
		const int off = c && *c && atoi(c) == 0, forced = c && atoi(c) == 1;
		on = (!off && period_ground_on() && (forced || resolve_roads_path())) ? 1 : 0;
	}
	return on;
}
int bob_pc_trace(void)
{
	static int t = -1;
	if (t < 0) { const char* e = getenv("BOB_TRACE_CONVOYS"); t = (e && *e && *e != '0') ? 1 : 0; }
	return t;
}

struct Seg { int16_t ax, az, bx, bz; uint8_t cls, pad; int16_t pad2; int32_t span; };
struct Span { double ax, az, bx, bz; };
static std::vector<Seg>* s_cells[NCELL * NCELL];
static unsigned char s_block[NCELL * NCELL];
static std::vector<Span> s_spans;
static long s_nseg = 0;

int bob_pc_block_state(int bx, int bz)
{
	if (bx < 0 || bz < 0 || bx >= NCELL || bz >= NCELL) return 1;
	return s_block[bz * NCELL + bx];
}
void bob_pc_block_done(int bx, int bz)
{
	if (bx < 0 || bz < 0 || bx >= NCELL || bz >= NCELL) return;
	s_block[bz * NCELL + bx] = 1;
}
int bob_pc_add_span(double ax, double az, double bx, double bz)
{
	Span s = { ax, az, bx, bz };
	s_spans.push_back(s);
	return int(s_spans.size()) - 1;
}
long bob_pc_segment_count(void) { return s_nseg; }

static inline int ifloor(double v) { int i = int(v); return (double(i) > v) ? i - 1 : i; }
static inline int iceil(double v) { int i = int(v); return (double(i) < v) ? i + 1 : i; }

static void add_piece(double ax, double az, double bx, double bz, int cls, int span)
{
	int c0 = ifloor((ax < bx ? ax : bx) / BLOCK), c1 = ifloor((ax > bx ? ax : bx) / BLOCK);
	int r0 = ifloor((az < bz ? az : bz) / BLOCK), r1 = ifloor((az > bz ? az : bz) / BLOCK);
	for (int r = r0; r <= r1; r++) for (int c = c0; c <= c1; c++) {
		if (c < 0 || r < 0 || c >= NCELL || r >= NCELL) continue;
		std::vector<Seg>*& v = s_cells[r * NCELL + c];
		if (!v) v = new std::vector<Seg>();
		const double ox = c * BLOCK, oz = r * BLOCK;
		Seg s;
		s.ax = int16_t(lround((ax - ox) / UNIT)); s.az = int16_t(lround((az - oz) / UNIT));
		s.bx = int16_t(lround((bx - ox) / UNIT)); s.bz = int16_t(lround((bz - oz) / UNIT));
		s.cls = uint8_t(cls); s.pad = 0; s.pad2 = 0; s.span = span;
		v->push_back(s); s_nseg++;
	}
}
void bob_pc_add_segment(double ax, double az, double bx, double bz, int cls, int span)
{
	const double len = hypot(bx - ax, bz - az);
	if (len < 1.0) return;
	int n = iceil(len / PIECE);
	for (int i = 0; i < n; i++) {
		double t0 = double(i) / n, t1 = double(i + 1) / n;
		add_piece(ax + (bx - ax) * t0, az + (bz - az) * t0, ax + (bx - ax) * t1, az + (bz - az) * t1, cls, span);
	}
}

static bob_pc_ground_fn s_ground = 0;
void bob_pc_set_ground(bob_pc_ground_fn fn) { s_ground = fn; }

int bob_pc_nearest_road(double x, double z, double max_dist, BobRoadHit* out)
{
	const int cx = ifloor(x / BLOCK), cz = ifloor(z / BLOCK);
	double best = max_dist * max_dist; const Seg* bs = 0; double bt = 0, box = 0, boz = 0;
	for (int r = cz - 1; r <= cz + 1; r++) for (int c = cx - 1; c <= cx + 1; c++) {
		if (c < 0 || r < 0 || c >= NCELL || r >= NCELL) continue;
		const std::vector<Seg>* v = s_cells[r * NCELL + c];
		if (!v) continue;
		const double ox = c * BLOCK, oz = r * BLOCK;
		for (size_t i = 0; i < v->size(); i++) {
			const Seg& s = (*v)[i];
			const double ax = ox + s.ax * UNIT, az = oz + s.az * UNIT, bx = ox + s.bx * UNIT, bz = oz + s.bz * UNIT;
			const double ex = bx - ax, ez = bz - az, l2 = ex * ex + ez * ez;
			if (l2 <= 0) continue;
			double t = ((x - ax) * ex + (z - az) * ez) / l2;
			if (t < 0) t = 0; else if (t > 1) t = 1;
			const double px = ax + ex * t, pz = az + ez * t, d2 = (x - px) * (x - px) + (z - pz) * (z - pz);
			if (d2 < best) { best = d2; bs = &s; bt = t; box = ox; boz = oz; }
		}
	}
	if (!bs) return 0;
	const double ax = box + bs->ax * UNIT, az = boz + bs->az * UNIT, bx = box + bs->bx * UNIT, bz = boz + bs->bz * UNIT;
	const double l = hypot(bx - ax, bz - az);
	out->x = ax + (bx - ax) * bt; out->z = az + (bz - az) * bt;
	out->dx = (bx - ax) / l; out->dz = (bz - az) / l;
	out->dist = sqrt(best); out->cls = bs->cls;
	out->bridge = bs->span >= 0 ? 1 : 0; out->has_deck = 0; out->deck_y = 0;
	if (out->bridge && s_ground && size_t(bs->span) < s_spans.size()) {
		const Span& sp = s_spans[bs->span];
		double ya, yb;
		if (s_ground(sp.ax, sp.az, &ya) && s_ground(sp.bx, sp.bz, &yb)) {
			const double ex = sp.bx - sp.ax, ez = sp.bz - sp.az, l2 = ex * ex + ez * ez;
			double t = l2 > 0 ? ((out->x - sp.ax) * ex + (out->z - sp.az) * ez) / l2 : 0;
			if (t < 0) t = 0; else if (t > 1) t = 1;
			out->deck_y = ya + (yb - ya) * t; out->has_deck = 1;
		}
	}
	return 1;
}

static long rss_kb(void)
{
	long pages = 0, res = 0;
	FILE* f = fopen("/proc/self/statm", "r");
	if (!f) return 0;
	if (fscanf(f, "%ld %ld", &pages, &res) != 2) res = 0;
	fclose(f);
	return res * 4;
}
namespace {
struct Rd {
	FILE* f; unsigned char buf[65536]; size_t n, i; int bad;
	int peek() { if (i >= n) { n = fread(buf, 1, sizeof buf, f); i = 0; if (!n) return -1; } return buf[i]; }
	int get() { int c = peek(); if (c >= 0) i++; return c; }
	void ws() { for (;;) { int c = peek(); if (c == ' ' || c == '\t' || c == '\n' || c == '\r') i++; else return; } }
	bool lit(char c) { ws(); if (peek() == c) { i++; return true; } return false; }
	bool str(char* out, int cap) {
		ws(); if (get() != '"') { bad = 1; return false; }
		int k = 0;
		for (;;) { int c = get(); if (c < 0) { bad = 1; return false; } if (c == '"') break;
			if (c == '\\') { c = get(); if (c == 'u') { for (int j = 0; j < 4; j++) get(); c = '?'; } }
			if (out && k < cap - 1) out[k++] = char(c); }
		if (out) out[k] = 0;
		return true;
	}
	bool num(double* v) {
		ws(); char t[64]; int k = 0;
		for (;;) { int c = peek(); if ((c >= '0' && c <= '9') || c == '-' || c == '+' || c == '.' || c == 'e' || c == 'E') { if (k < 63) t[k++] = char(c); i++; } else break; }
		t[k] = 0; if (!k) { bad = 1; return false; }
		static const double P10[16] = { 1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15 };
		int j = 0, neg = 0, nd = 0, nf = -1; long long m = 0;
		if (t[0] == '-' || t[0] == '+') { neg = t[0] == '-'; j = 1; }
		for (; j < k; j++) {
			if (t[j] >= '0' && t[j] <= '9') { m = m * 10 + (t[j] - '0'); nd++; if (nf >= 0) nf++; }
			else if (t[j] == '.' && nf < 0) nf = 0;
			else { nd = 99; break; }
		}
		if (nd == 0 || nd > 15) { *v = strtod(t, 0); return true; }
		double d = double(m); if (nf > 0) d /= P10[nf];
		*v = neg ? -d : d; return true;
	}
	void skip() {
		ws(); int c = peek();
		if (c == '"') { str(0, 0); return; }
		if (c == '{') { i++; if (lit('}')) return; do { str(0, 0); if (!lit(':')) { bad = 1; return; } skip(); } while (!bad && lit(',')); if (!lit('}')) bad = 1; return; }
		if (c == '[') { i++; if (lit(']')) return; do { skip(); } while (!bad && lit(',')); if (!lit(']')) bad = 1; return; }
		if (c == 't' || c == 'f' || c == 'n') { while (peek() >= 'a' && peek() <= 'z') i++; return; }
		double d; num(&d);
	}
	bool boolean(int* v) { ws(); int c = peek(); if (c == 't') { *v = 1; skip(); return true; } if (c == 'f') { *v = 0; skip(); return true; } skip(); *v = 0; return true; }
};
}

int bob_pc_load_roads1(const char* path)
{
	FILE* f = fopen(path, "rb");
	if (!f) { if (bob_pc_trace()) fprintf(stderr, "[convoy] roads: cannot open %s\n", path); return 0; }
	struct timespec t0, t1; clock_gettime(CLOCK_MONOTONIC, &t0);
	const long rss0 = rss_kb();
	Rd* r = new Rd(); r->f = f; r->n = r->i = 0; r->bad = 0;
	char key[64], fmt[32] = "", cls[32];
	long nlines = 0, nbridge = 0, npts = 0; const long seg0 = s_nseg;
	std::vector<double> pts;
	if (!r->lit('{')) r->bad = 1;
	else if (!r->lit('}')) do {
		if (!r->str(key, sizeof key) || !r->lit(':')) { r->bad = 1; break; }
		if (!strcmp(key, "format")) r->str(fmt, sizeof fmt);
		else if (!strcmp(key, "lines")) {
			if (!r->lit('[')) { r->bad = 1; break; }
			if (r->lit(']')) continue;
			do {
				if (!r->lit('{')) { r->bad = 1; break; }
				int bridge = 0; cls[0] = 0; pts.clear();
				if (!r->lit('}')) do {
					if (!r->str(key, sizeof key) || !r->lit(':')) { r->bad = 1; break; }
					if (!strcmp(key, "class")) r->str(cls, sizeof cls);
					else if (!strcmp(key, "bridge")) r->boolean(&bridge);
					else if (!strcmp(key, "pts")) {
						if (!r->lit('[')) { r->bad = 1; break; }
						if (!r->lit(']')) do {
							double u, v;
							if (!r->lit('[') || !r->num(&u) || !r->lit(',') || !r->num(&v)) { r->bad = 1; break; }
							while (r->lit(',')) { double extra; r->num(&extra); }
							if (!r->lit(']')) { r->bad = 1; break; }
							pts.push_back(u * 100.0); pts.push_back(v * 100.0);
						} while (!r->bad && r->lit(','));
						if (!r->bad && !r->lit(']')) r->bad = 1;
					}
					else r->skip();
				} while (!r->bad && r->lit(','));
				if (r->bad || !r->lit('}')) { r->bad = 1; break; }
				const int c = !strcmp(cls, "main") ? 1 : !strcmp(cls, "secondary") ? 2 : 3;
				const size_t np = pts.size() / 2;
				if (np >= 2) {
					int span = -1;
					if (bridge) { span = bob_pc_add_span(pts[0], pts[1], pts[2 * np - 2], pts[2 * np - 1]); nbridge++; }
					for (size_t k = 0; k + 1 < np; k++)
						bob_pc_add_segment(pts[2 * k], pts[2 * k + 1], pts[2 * k + 2], pts[2 * k + 3], c, span);
					nlines++; npts += long(np);
				}
			} while (!r->bad && r->lit(','));
			if (!r->bad && !r->lit(']')) r->bad = 1;
		}
		else r->skip();
	} while (!r->bad && r->lit(','));
	const int ok = !r->bad && !strcmp(fmt, "roads1");
	fclose(f); delete r;
	clock_gettime(CLOCK_MONOTONIC, &t1);
	fprintf(stderr, "[convoy] roads %s: format=%s lines=%ld bridges=%ld points=%ld pieces=%ld load %.0f ms rss +%ld kB%s\n", path, fmt,
		nlines, nbridge, npts, s_nseg - seg0, (t1.tv_sec - t0.tv_sec) * 1e3 + (t1.tv_nsec - t0.tv_nsec) * 1e-6, rss_kb() - rss0,
		ok ? "" : " -- NOT a valid roads1 file");
	return ok;
}

int bob_pc_game_source(void)
{
	static int g = -1;
	if (g < 0) {
		const char* p = resolve_roads_path();
		g = 1;
		if (p && *p) { if (bob_pc_load_roads1(p)) g = 0; else fprintf(stderr, "[convoy] falling back to the game's own road lines\n"); }
	}
	return g;
}

namespace {
struct VState { double offx, offz, offy, dh; int snapped; double seen; };
}
static std::unordered_map<const void*, VState> s_state;
static double s_clock = -1;
void bob_pc_set_clock(double s) { s_clock = s; }
static double now_s()
{
	if (s_clock >= 0) return s_clock;
	struct timespec ts; clock_gettime(CLOCK_MONOTONIC, &ts);
	return ts.tv_sec + ts.tv_nsec * 1e-9;
}
static double wrap_pi(double a) { while (a > M_PI) a -= 2 * M_PI; while (a < -M_PI) a += 2 * M_PI; return a; }
static double env_m(const char* name, double dflt) { const char* e = getenv(name); return (e && *e) ? atof(e) * 100.0 : dflt; }

int bob_pc_snap(const void* key, double x, double y, double z, double hdg, double speed,
                double* ox, double* oy, double* oz, double* ohdg)
{
	static const double R_ON = env_m("BOB_PERIOD_CONVOYS_SNAP_M", 3000.0), R_OFF = R_ON * 1.5;
	static const double A_ON = env_m("BOB_PERIOD_CONVOYS_ANGLE", 3500.0) / 100.0 * M_PI / 180.0, A_OFF = A_ON * 50.0 / 35.0;
	static const double LANE = 180.0, TAU = 0.25;
	const double t = now_s();
	std::unordered_map<const void*, VState>::iterator it = s_state.find(key);
	const bool fresh = (it == s_state.end()) || (t - it->second.seen > 2.0);
	if (it == s_state.end()) {
		if (s_state.size() > 4096) {
			for (std::unordered_map<const void*, VState>::iterator j = s_state.begin(); j != s_state.end();)
				if (t - j->second.seen > 5.0) j = s_state.erase(j); else ++j;
		}
		it = s_state.insert(std::make_pair(key, VState())).first;
	}
	VState& st = it->second;
	if (fresh) { st.offx = st.offz = st.offy = st.dh = 0; st.snapped = 0; st.seen = t; }
	double dt = t - st.seen; if (dt < 0) dt = 0; if (dt > 0.2) dt = 0.2;
	st.seen = t;

	double tx = 0, tz = 0, ty = 0, th = 0; int snap = 0;
	BobRoadHit h;
	const double vx = sin(hdg), vz = cos(hdg);
	if ((st.snapped || speed > 0) && bob_pc_nearest_road(x, z, st.snapped ? R_OFF : R_ON, &h)) {
		const double c = vx * h.dx + vz * h.dz;
		const double ang = acos(fabs(c) > 1 ? 1 : fabs(c));
		if (ang <= (st.snapped ? A_OFF : A_ON)) {
			const double dx = c >= 0 ? h.dx : -h.dx, dz = c >= 0 ? h.dz : -h.dz;
			const double nx = dz, nz = -dx;
			double side = (x - h.x) * nx + (z - h.z) * nz;
			if (side > LANE) side = LANE; else if (side < -LANE) side = -LANE;
			const double px = h.x + nx * side, pz = h.z + nz * side;
			tx = px - x; tz = pz - z;
			double gy;
			if (h.has_deck) ty = h.deck_y - y;
			else if (s_ground && s_ground(px, pz, &gy)) ty = gy - y;
			th = wrap_pi(atan2(dx, dz) - hdg);
			snap = 1;
		}
	}
	st.snapped = snap;
	if (fresh) { st.offx = tx; st.offz = tz; st.offy = ty; st.dh = th; }
	else {
		const double a = 1.0 - exp(-dt / TAU);
		st.offx += (tx - st.offx) * a; st.offz += (tz - st.offz) * a; st.offy += (ty - st.offy) * a;
		st.dh = wrap_pi(st.dh + wrap_pi(th - st.dh) * a);
	}
	*ox = x + st.offx; *oy = y + st.offy; *oz = z + st.offz; *ohdg = hdg + st.dh;
	return (st.offx != 0 || st.offz != 0 || st.offy != 0 || st.dh != 0) ? 1 : 0;
}

#ifdef BOB_PC_SELFTEST
static int flat_ground(double x, double z, double* y) { (void)z; *y = 1000.0 + x * 0.01; return 1; }
static int fails = 0;
#define CHECK(c, ...) do { if (c) printf("ok   "); else { printf("FAIL "); fails++; } printf(__VA_ARGS__); printf("\n"); } while (0)
int main(int argc, char** argv)
{
	if (argc < 2) { fprintf(stderr, "usage: %s roads.json\n", argv[0]); return 2; }
	setenv("BOB_TRACE_CONVOYS", "1", 1);
	CHECK(bob_pc_load_roads1(argv[1]) == 1, "roads1 file loads");
	CHECK(bob_pc_segment_count() > 0, "segments stored: %ld", bob_pc_segment_count());
	bob_pc_set_ground(flat_ground);
	BobRoadHit h;
	CHECK(bob_pc_nearest_road(120000.0, 101000.0, 3000.0, &h) && fabs(h.x - 120000.0) < 6 && fabs(h.z - 100000.0) < 6 && h.cls == 1 && !h.bridge,
		"nearest point on the main road (%.0f, %.0f) cls %d", h.x, h.z, h.cls);
	CHECK(!bob_pc_nearest_road(120000.0, 104000.0, 3000.0, &h), "nothing within 30 m at 40 m off");
	CHECK(bob_pc_nearest_road(200500.0, 123000.0, 3000.0, &h) && h.bridge && h.has_deck && fabs(h.deck_y - 3000.0) < 1 && h.cls == 2,
		"bridge: deck %.1f cm (ground at both ends 3000)", h.deck_y);
	double x, y, z, hd;
	bob_pc_set_clock(10.0);
	int m = bob_pc_snap((void*)1, 130000.0, 900.0, 100800.0, -M_PI / 2 + 0.2, 500.0, &x, &y, &z, &hd);
	CHECK(m && fabs(z - (100000.0 + 180.0)) < 6 && fabs(x - 130000.0) < 6, "snapped onto the road with one lane of side offset: z=%.0f", z);
	CHECK(fabs(wrap_pi(hd - (-M_PI / 2))) < 1e-6, "heading follows the road, westward (%.3f rad)", hd);
	CHECK(fabs(y - (1000.0 + 1300.0)) < 1, "height is the ground at the drawn point: %.1f", y);
	m = bob_pc_snap((void*)2, 125000.0, 900.0, 100500.0, 0.0, 500.0, &x, &y, &z, &hd);
	CHECK(!m && x == 125000.0 && z == 100500.0, "a vehicle crossing the road at 90 degrees stays a field crossing");
	m = bob_pc_snap((void*)3, 125000.0, 900.0, 100500.0, M_PI / 2, 0.0, &x, &y, &z, &hd);
	CHECK(!m, "a parked vehicle is not pulled onto the road");
	bob_pc_set_clock(10.05);
	bob_pc_snap((void*)1, 132000.0, 900.0, 106000.0, -M_PI / 2, 500.0, &x, &y, &z, &hd);
	const double off = z - 106000.0;
	CHECK(off < -100 && off > -6000, "leaving the road eases out (offset %.0f cm after 50 ms)", off);
	for (int k = 0; k < 60; k++) { bob_pc_set_clock(10.1 + 0.05 * k); bob_pc_snap((void*)1, 132000.0, 900.0, 106000.0, -M_PI / 2, 500.0, &x, &y, &z, &hd); }
	CHECK(fabs(z - 106000.0) < 1, "and is back on its sim position after 3 s (%.2f cm)", z - 106000.0);
	printf("%s: %d failed\n", fails ? "FAIL" : "PASS", fails);
	return fails ? 1 : 0;
}
#endif

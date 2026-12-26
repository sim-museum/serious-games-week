// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_routes.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <algorithm>
#include <queue>
#include <unordered_map>
#include <string>

static const int     CELLSH = 17;
static const int     NCELL  = 512;
static const int32_t PIECE  = 16000;
static const int32_t MERGE  = 1000;
static const int32_t SIMPLIFY = 1000;
static const int     MAXVIA = 48;
static const int     KCAND  = 4;
static const int64_t NOPATH_PEN = 100000;
static const int64_t SNAPW = 2;

int64_t bob_pr_isqrt(int64_t v)
{
	if (v <= 0) return 0;
	uint64_t x = (uint64_t)v, r = 0, bit = 1ULL << 62;
	while (bit > x) bit >>= 2;
	while (bit) {
		if (x >= r + bit) { x -= r + bit; r = (r >> 1) + bit; } else r >>= 1;
		bit >>= 2;
	}
	return (int64_t)r;
}
static inline int64_t rdiv(int64_t n, int64_t d)
{
	return n >= 0 ? (n + d / 2) / d : -((-n + d / 2) / d);
}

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

int bob_pr_switch_local(void)
{
	static int on = -1;
	if (on < 0) {
		const char* e = getenv("BOB_PERIOD_CONVOY_ROUTES");
		on = (!(e && *e && atoi(e) == 0) && period_ground_on()) ? 1 : 0;
	}
	return on;
}
int bob_pr_limit_cm(void)
{
	static int lim = -1;
	if (lim < 0) {
		const char* e = getenv("BOB_PERIOD_CONVOY_ROUTES_M");
		int m = (e && atoi(e) > 0) ? atoi(e) : 500;
		if (m > 1300) m = 1300;
		lim = m * 100;
	}
	return lim;
}
int bob_pr_trace(void)
{
	static int t = -1;
	if (t < 0) { const char* e = getenv("BOB_TRACE_ROUTES"); t = (e && *e && *e != '0') ? 1 : 0; }
	return t;
}
const char* bob_pr_roads_path(void)
{
	return resolve_roads_path();
}

static uint64_t fnv64(const unsigned char* p, size_t n, uint64_t h)
{
	for (size_t i = 0; i < n; i++) { h ^= p[i]; h *= 1099511628211ULL; }
	return h;
}
static const uint64_t FNV0 = 14695981039346656037ULL;
static int read_file(const char* path, std::vector<char>* out)
{
	FILE* f = fopen(path, "rb");
	if (!f) return 0;
	char buf[1 << 16]; size_t r;
	out->clear();
	while ((r = fread(buf, 1, sizeof buf, f)) > 0) out->insert(out->end(), buf, buf + r);
	fclose(f);
	return 1;
}
static int      s_hash_done = 0;
static uint64_t s_hash = 0;
uint64_t bob_pr_roads_hash(void)
{
	if (!s_hash_done) {
		s_hash_done = 1;
		const char* p = bob_pr_roads_path();
		std::vector<char> b;
		if (p && read_file(p, &b) && !b.empty()) s_hash = fnv64((const unsigned char*)&b[0], b.size(), FNV0);
	}
	return s_hash;
}

static int s_veto = 0, s_applied = 0;
void bob_pr_session_veto(const char* why)
{
	if (s_veto) return;
	s_veto = 1;
	fprintf(stderr, "[routes] BOB_PERIOD_CONVOY_ROUTES off on both sides (until this game is restarted): %s\n", why), fflush(stderr);
}
int  bob_pr_vetoed(void) { return s_veto; }
void bob_pr_mark_applied(void) { s_applied = 1; }
int  bob_pr_applied(void) { return s_applied; }
static int configured_on(void) { return bob_pr_switch_local() && bob_pr_roads_hash() != 0; }
void bob_pr_session_token(char* out, int n)
{
	snprintf(out, n, "routes1 on=%d hash=%016llx lim=%d veto=%d", configured_on(), (unsigned long long)bob_pr_roads_hash(),
		bob_pr_limit_cm(), s_veto);
}
int bob_pr_session_check(const char* peer, const char* who)
{
	int pon = 0, plim = 0, pveto = 0; unsigned long long ph = 0;
	const int ok = peer && sscanf(peer, "routes1 on=%d hash=%llx lim=%d veto=%d", &pon, &ph, &plim, &pveto) >= 3;
	const int on = configured_on();
	if (!ok) pon = pveto = 0;
	if (!on && !pon) return 1;
	if (s_veto) return 0;
	char why[256];
	if (on && pveto) {
		snprintf(why, sizeof why, "%s already runs this session without it (an earlier peer differed)", who);
		bob_pr_session_veto(why);
		return 0;
	}
	if (on && pon && ph == (unsigned long long)bob_pr_roads_hash() && plim == bob_pr_limit_cm()) {
		fprintf(stderr, "[routes] session check with %s: both on, same roads file %016llx, limit %d m\n", who, ph, plim / 100), fflush(stderr);
		return 1;
	}
	if (on != pon)
		snprintf(why, sizeof why, "it is %s here and %s on %s", on ? "on" : "off", pon ? "on" : (ok ? "off" : "missing"), who);
	else if (ph != (unsigned long long)bob_pr_roads_hash())
		snprintf(why, sizeof why, "different roads files (%016llx here, %016llx on %s)", (unsigned long long)bob_pr_roads_hash(), ph, who);
	else
		snprintf(why, sizeof why, "different limits (%d m here, %d m on %s)", bob_pr_limit_cm() / 100, plim / 100, who);
	bob_pr_session_veto(why);
	return 0;
}

struct Piece { int32_t ax, az, bx, bz, line, seg; };
static std::vector<int32_t> s_px, s_pz;
static std::vector<int64_t> s_cum;
static std::vector<int32_t> s_lstart;
static std::vector<uint8_t> s_lcls, s_lbridge;
static std::vector<Piece>   s_pieces;
static std::vector<int32_t> s_cstart, s_cidx;
static std::vector<int32_t> s_ln0, s_ln1;
static std::vector<int32_t> s_nx, s_nz;
static std::vector<int32_t> s_astart, s_adj;
static int s_load_state = 0;

namespace {
struct P {
	const char* s; const char* e; int bad;
	void ws() { while (s < e && (*s == ' ' || *s == '\n' || *s == '\r' || *s == '\t')) s++; }
	bool lit(char c) { ws(); if (s < e && *s == c) { s++; return true; } return false; }
	bool str(char* out, int n) {
		ws(); if (s >= e || *s != '"') { bad = 1; return false; }
		s++; int k = 0;
		while (s < e && *s != '"') { if (*s == '\\' && s + 1 < e) s++; if (k < n - 1) out[k++] = *s; s++; }
		if (s >= e) { bad = 1; return false; }
		s++; out[k] = 0; return true;
	}
	bool cm(int32_t* v) {
		ws(); int neg = 0;
		if (s < e && (*s == '-' || *s == '+')) { neg = *s == '-'; s++; }
		int64_t ip = 0, fr = 0; int nd = 0, nf = 0, up = 0;
		while (s < e && *s >= '0' && *s <= '9') { if (++nd > 9) { bad = 1; return false; } ip = ip * 10 + (*s - '0'); s++; }
		if (s < e && *s == '.') {
			s++;
			while (s < e && *s >= '0' && *s <= '9') { if (nf < 2) fr = fr * 10 + (*s - '0'); else if (nf == 2) up = *s >= '5'; nf++; s++; }
		}
		if (!nd && !nf) { bad = 1; return false; }
		if (s < e && (*s == 'e' || *s == 'E')) { bad = 1; return false; }
		if (nf == 0) fr = 0; else if (nf == 1) fr *= 10;
		int64_t c = ip * 100 + fr + up;
		*v = int32_t(neg ? -c : c);
		return true;
	}
	void skip() {
		ws(); if (s >= e) { bad = 1; return; }
		if (*s == '"') { char t[8]; str(t, sizeof t); return; }
		if (*s == '{' || *s == '[') {
			int depth = 0;
			while (s < e) {
				const char c = *s;
				if (c == '"') { char t[8]; str(t, sizeof t); if (bad) return; continue; }
				s++;
				if (c == '{' || c == '[') depth++;
				else if (c == '}' || c == ']') { if (--depth == 0) return; }
			}
			bad = 1; return;
		}
		while (s < e && *s != ',' && *s != '}' && *s != ']') s++;
	}
};
}

static void add_pieces(int line)
{
	const int p0 = s_lstart[line], p1 = s_lstart[line + 1];
	for (int k = p0; k + 1 < p1; k++) {
		const int64_t ex = int64_t(s_px[k + 1]) - s_px[k], ez = int64_t(s_pz[k + 1]) - s_pz[k];
		const int64_t len = bob_pr_isqrt(ex * ex + ez * ez) + 1;
		const int64_t n = (len + PIECE - 1) / PIECE;
		for (int64_t i = 0; i < n; i++) {
			Piece q;
			q.ax = int32_t(s_px[k] + ex * i / n);       q.az = int32_t(s_pz[k] + ez * i / n);
			q.bx = int32_t(s_px[k] + ex * (i + 1) / n); q.bz = int32_t(s_pz[k] + ez * (i + 1) / n);
			q.line = line; q.seg = k - p0;
			s_pieces.push_back(q);
		}
	}
}

static int cell_of(int32_t v) { return v < 0 ? -1 : (v >> CELLSH); }

static void build_cells(void)
{
	s_cstart.assign(NCELL * NCELL + 1, 0);
	for (int pass = 0; pass < 2; pass++) {
		std::vector<int32_t> fill;
		if (pass == 1) { for (int i = 1; i <= NCELL * NCELL; i++) s_cstart[i] += s_cstart[i - 1]; s_cidx.assign(s_cstart[NCELL * NCELL], 0); fill.assign(s_cstart.begin(), s_cstart.end() - 1); }
		for (size_t i = 0; i < s_pieces.size(); i++) {
			const Piece& q = s_pieces[i];
			const int c0 = cell_of(std::min(q.ax, q.bx)), c1 = cell_of(std::max(q.ax, q.bx));
			const int r0 = cell_of(std::min(q.az, q.bz)), r1 = cell_of(std::max(q.az, q.bz));
			for (int r = r0; r <= r1; r++) for (int c = c0; c <= c1; c++) {
				if (c < 0 || r < 0 || c >= NCELL || r >= NCELL) continue;
				if (pass == 0) s_cstart[r * NCELL + c + 1]++;
				else s_cidx[fill[r * NCELL + c]++] = int32_t(i);
			}
		}
	}
}

static void build_graph(void)
{
	const int nl = int(s_lstart.size()) - 1;
	s_ln0.assign(nl, -1); s_ln1.assign(nl, -1);
	std::unordered_map<int64_t, std::vector<int32_t> > grid;
	for (int l = 0; l < nl; l++) for (int end = 0; end < 2; end++) {
		const int p = end ? s_lstart[l + 1] - 1 : s_lstart[l];
		const int32_t x = s_px[p], z = s_pz[p];
		const int64_t gx = x >> 10, gz = z >> 10;
		int best = -1; int64_t bd = int64_t(MERGE) * MERGE + 1;
		for (int64_t r = gz - 1; r <= gz + 1; r++) for (int64_t c = gx - 1; c <= gx + 1; c++) {
			std::unordered_map<int64_t, std::vector<int32_t> >::const_iterator it = grid.find(r * 1000003 + c);
			if (it == grid.end()) continue;
			for (size_t j = 0; j < it->second.size(); j++) {
				const int nd = it->second[j];
				const int64_t dx = int64_t(s_nx[nd]) - x, dz = int64_t(s_nz[nd]) - z, d = dx * dx + dz * dz;
				if (d < bd || (d == bd && nd < best)) { bd = d; best = nd; }
			}
		}
		if (best < 0) {
			best = int(s_nx.size()); s_nx.push_back(x); s_nz.push_back(z);
			grid[gz * 1000003 + gx].push_back(best);
		}
		(end ? s_ln1 : s_ln0)[l] = best;
	}
	const int nn = int(s_nx.size());
	s_astart.assign(nn + 1, 0);
	for (int l = 0; l < nl; l++) { s_astart[s_ln0[l] + 1]++; if (s_ln1[l] != s_ln0[l]) s_astart[s_ln1[l] + 1]++; }
	for (int i = 1; i <= nn; i++) s_astart[i] += s_astart[i - 1];
	s_adj.assign(s_astart[nn], 0);
	std::vector<int32_t> fill(s_astart.begin(), s_astart.end() - 1);
	for (int l = 0; l < nl; l++) { s_adj[fill[s_ln0[l]]++] = l; if (s_ln1[l] != s_ln0[l]) s_adj[fill[s_ln1[l]]++] = l; }
}

int bob_pr_load(const char* path)
{
	if (s_load_state) return s_load_state > 0;
	s_load_state = -1;
	std::vector<char> b;
	if (!path || !read_file(path, &b) || b.empty()) { fprintf(stderr, "[routes] cannot read the roads file %s\n", path ? path : "(BOB_PERIOD_ROADS unset)"); return 0; }
	if (!s_hash_done) { s_hash_done = 1; s_hash = fnv64((const unsigned char*)&b[0], b.size(), FNV0); }
	P r; r.s = &b[0]; r.e = r.s + b.size(); r.bad = 0;
	char key[64], fmt[32] = "", cls[32];
	long nbridge = 0;
	s_lstart.clear(); s_px.clear(); s_pz.clear(); s_lcls.clear(); s_lbridge.clear();
	if (!r.lit('{')) r.bad = 1;
	else if (!r.lit('}')) do {
		if (!r.str(key, sizeof key) || !r.lit(':')) { r.bad = 1; break; }
		if (!strcmp(key, "format")) r.str(fmt, sizeof fmt);
		else if (!strcmp(key, "lines")) {
			if (!r.lit('[')) { r.bad = 1; break; }
			if (r.lit(']')) continue;
			do {
				if (!r.lit('{')) { r.bad = 1; break; }
				int bridge = 0; cls[0] = 0;
				const size_t first = s_px.size();
				if (!r.lit('}')) do {
					if (!r.str(key, sizeof key) || !r.lit(':')) { r.bad = 1; break; }
					if (!strcmp(key, "class")) r.str(cls, sizeof cls);
					else if (!strcmp(key, "bridge")) { r.ws(); bridge = (r.s < r.e && *r.s == 't'); r.skip(); }
					else if (!strcmp(key, "pts")) {
						if (!r.lit('[')) { r.bad = 1; break; }
						if (!r.lit(']')) do {
							int32_t u, v;
							if (!r.lit('[') || !r.cm(&u) || !r.lit(',') || !r.cm(&v)) { r.bad = 1; break; }
							while (r.lit(',')) r.skip();
							if (!r.lit(']')) { r.bad = 1; break; }
							s_px.push_back(u); s_pz.push_back(v);
						} while (!r.bad && r.lit(','));
						if (!r.bad && !r.lit(']')) r.bad = 1;
					}
					else r.skip();
				} while (!r.bad && r.lit(','));
				if (r.bad || !r.lit('}')) { r.bad = 1; break; }
				if (s_px.size() - first >= 2) {
					s_lstart.push_back(int32_t(first));
					s_lcls.push_back(!strcmp(cls, "main") ? 1 : !strcmp(cls, "secondary") ? 2 : 3);
					s_lbridge.push_back(uint8_t(bridge));
					nbridge += bridge;
				} else { s_px.resize(first); s_pz.resize(first); }
			} while (!r.bad && r.lit(','));
			if (!r.bad && !r.lit(']')) r.bad = 1;
		}
		else r.skip();
	} while (!r.bad && r.lit(','));
	if (r.bad || strcmp(fmt, "roads1")) {
		fprintf(stderr, "[routes] %s is not a valid roads1 file (format=%s, parse error=%d)\n", path, fmt, r.bad);
		s_lstart.clear(); s_px.clear(); s_pz.clear();
		return 0;
	}
	const int nl = int(s_lstart.size());
	s_lstart.push_back(int32_t(s_px.size()));
	s_cum.assign(s_px.size(), 0);
	for (int l = 0; l < nl; l++)
		for (int k = s_lstart[l] + 1; k < s_lstart[l + 1]; k++) {
			const int64_t dx = int64_t(s_px[k]) - s_px[k - 1], dz = int64_t(s_pz[k]) - s_pz[k - 1];
			s_cum[k] = s_cum[k - 1] + bob_pr_isqrt(dx * dx + dz * dz);
		}
	s_pieces.clear();
	for (int l = 0; l < nl; l++) add_pieces(l);
	build_cells();
	build_graph();
	fprintf(stderr, "[routes] roads %s: hash %016llx, lines=%d bridges=%ld points=%d pieces=%d nodes=%d\n", path,
		(unsigned long long)s_hash, nl, nbridge, int(s_px.size()), int(s_pieces.size()), int(s_nx.size())), fflush(stderr);
	s_load_state = 1;
	return 1;
}

int bob_pr_active(void)
{
	if (!bob_pr_switch_local() || s_veto) return 0;
	return bob_pr_load(bob_pr_roads_path());
}

static void foot_on(const Piece& q, int32_t x, int32_t z, int32_t* fx, int32_t* fz, int64_t* d2)
{
	const int64_t ex = int64_t(q.bx) - q.ax, ez = int64_t(q.bz) - q.az;
	const int64_t dx = int64_t(x) - q.ax, dz = int64_t(z) - q.az;
	const int64_t den = ex * ex + ez * ez, num = dx * ex + dz * ez;
	int64_t ox, oz;
	if (den == 0 || num <= 0) { ox = q.ax; oz = q.az; }
	else if (num >= den) { ox = q.bx; oz = q.bz; }
	else { ox = q.ax + rdiv(ex * num, den); oz = q.az + rdiv(ez * num, den); }
	*fx = int32_t(ox); *fz = int32_t(oz);
	const int64_t rx = int64_t(x) - ox, rz = int64_t(z) - oz;
	*d2 = rx * rx + rz * rz;
}
static bool better(int64_t d2, int32_t line, int32_t seg, const BobPrHit& h)
{
	if (d2 != h.d2) return d2 < h.d2;
	if (line != h.line) return line < h.line;
	return seg < h.seg;
}
static void fill_hit(BobPrHit* h, int32_t fx, int32_t fz, int64_t d2, const Piece& q)
{
	h->x = fx; h->z = fz; h->d2 = d2; h->line = q.line; h->seg = q.seg;
	h->dist = int32_t(bob_pr_isqrt(d2)); h->bridge = s_lbridge[q.line]; h->cls = s_lcls[q.line];
}
int bob_pr_candidates(int32_t x, int32_t z, int32_t maxcm, BobPrHit* out, int k)
{
	if (s_load_state <= 0 || k <= 0) return 0;
	if (maxcm > 131000) maxcm = 131000;
	const int64_t max2 = int64_t(maxcm) * maxcm;
	const int cx = cell_of(x), cz = cell_of(z);
	std::vector<BobPrHit> per;
	for (int r = cz - 1; r <= cz + 1; r++) for (int c = cx - 1; c <= cx + 1; c++) {
		if (c < 0 || r < 0 || c >= NCELL || r >= NCELL) continue;
		for (int32_t i = s_cstart[r * NCELL + c]; i < s_cstart[r * NCELL + c + 1]; i++) {
			const Piece& q = s_pieces[s_cidx[i]];
			int32_t fx, fz; int64_t d2;
			foot_on(q, x, z, &fx, &fz, &d2);
			if (d2 > max2) continue;
			size_t j = 0;
			while (j < per.size() && per[j].line != q.line) j++;
			if (j == per.size()) { BobPrHit h; fill_hit(&h, fx, fz, d2, q); per.push_back(h); }
			else if (better(d2, q.line, q.seg, per[j])) fill_hit(&per[j], fx, fz, d2, q);
		}
	}
	struct Cmp { bool operator()(const BobPrHit& a, const BobPrHit& b) const { return a.d2 != b.d2 ? a.d2 < b.d2 : a.line < b.line; } };
	std::sort(per.begin(), per.end(), Cmp());
	const int n = int(per.size()) < k ? int(per.size()) : k;
	for (int i = 0; i < n; i++) out[i] = per[i];
	return n;
}
int bob_pr_nearest(int32_t x, int32_t z, int32_t maxcm, BobPrHit* out)
{
	return bob_pr_candidates(x, z, maxcm, out, 1);
}

static int64_t along(const BobPrHit& h)
{
	const int p = s_lstart[h.line] + h.seg;
	const int64_t dx = int64_t(h.x) - s_px[p], dz = int64_t(h.z) - s_pz[p];
	return s_cum[p] + bob_pr_isqrt(dx * dx + dz * dz);
}
static int64_t line_len(int l) { return s_cum[s_lstart[l + 1] - 1]; }
static void push_pt(std::vector<int32_t>* v, int p)
{
	const size_t n = v->size();
	if (n >= 2 && (*v)[n - 2] == s_px[p] && (*v)[n - 1] == s_pz[p]) return;
	v->push_back(s_px[p]); v->push_back(s_pz[p]);
}

int bob_pr_path(const BobPrHit& a, const BobPrHit& b, int64_t maxcost, std::vector<int32_t>* xz, int64_t* cost)
{
	xz->clear();
	if (s_load_state <= 0 || a.line < 0 || b.line < 0) return 0;
	const int64_t aa = along(a), ab = along(b);
	const int la = a.line, lb = b.line, pa = s_lstart[la], pb = s_lstart[lb];
	if (la == lb) {
		const int64_t c = aa > ab ? aa - ab : ab - aa;
		if (c > maxcost) return 0;
		if (a.seg < b.seg) for (int k = a.seg + 1; k <= b.seg; k++) push_pt(xz, pa + k);
		else if (a.seg > b.seg) for (int k = a.seg; k >= b.seg + 1; k--) push_pt(xz, pa + k);
		*cost = c;
		return 1;
	}
	const int nn = int(s_nx.size());
	static std::vector<int64_t> dist; static std::vector<int32_t> pline, pnode;
	if (int(dist.size()) != nn) { dist.assign(nn, INT64_MAX); pline.assign(nn, -1); pnode.assign(nn, -1); }
	std::vector<int32_t> touched;
	typedef std::pair<int64_t, int32_t> E;
	std::priority_queue<E, std::vector<E>, std::greater<E> > pq;
	const int32_t s0 = s_ln0[la], s1 = s_ln1[la], t0 = s_ln0[lb], t1 = s_ln1[lb];
	const int64_t c0 = aa, c1 = line_len(la) - aa;
	if (c0 < dist[s0]) { if (dist[s0] == INT64_MAX) touched.push_back(s0); dist[s0] = c0; pline[s0] = -1; pnode[s0] = -1; pq.push(E(c0, s0)); }
	if (c1 < dist[s1]) { if (dist[s1] == INT64_MAX) touched.push_back(s1); dist[s1] = c1; pline[s1] = -2; pnode[s1] = -1; pq.push(E(c1, s1)); }
	int64_t best = INT64_MAX; int32_t bend = -1; int pops = 0;
	while (!pq.empty()) {
		const E top = pq.top(); pq.pop();
		const int64_t c = top.first; const int32_t u = top.second;
		if (c > dist[u]) continue;
		if (c >= best || c > maxcost || ++pops > 50000) break;
		if (u == t0 && c + ab < best) { best = c + ab; bend = u; }
		if (u == t1 && c + (line_len(lb) - ab) < best) { best = c + (line_len(lb) - ab); bend = u; }
		for (int32_t i = s_astart[u]; i < s_astart[u + 1]; i++) {
			const int32_t l = s_adj[i];
			if (l == la || l == lb) continue;
			const int32_t v = s_ln0[l] == u ? s_ln1[l] : s_ln0[l];
			if (v == u) continue;
			const int64_t nc = c + line_len(l);
			if (nc < dist[v]) { if (dist[v] == INT64_MAX) touched.push_back(v); dist[v] = nc; pline[v] = l; pnode[v] = u; pq.push(E(nc, v)); }
		}
	}
	int ok = 0;
	if (bend >= 0 && best <= maxcost) {
		std::vector<int32_t> chain;
		int32_t n = bend;
		while (pline[n] >= 0) { chain.push_back(pline[n]); n = pnode[n]; }
		if (pline[n] == -1) for (int k = a.seg; k >= 0; k--) push_pt(xz, pa + k);
		else for (int k = a.seg + 1; k < s_lstart[la + 1] - pa; k++) push_pt(xz, pa + k);
		int32_t at = n;
		for (int i = int(chain.size()) - 1; i >= 0; i--) {
			const int l = chain[i], p0 = s_lstart[l], p1 = s_lstart[l + 1];
			if (s_ln0[l] == at) { for (int k = p0 + 1; k < p1; k++) push_pt(xz, k); at = s_ln1[l]; }
			else { for (int k = p1 - 2; k >= p0; k--) push_pt(xz, k); at = s_ln0[l]; }
		}
		if (bend == t0) for (int k = 0; k <= b.seg; k++) push_pt(xz, pb + k);
		else for (int k = s_lstart[lb + 1] - pb - 1; k >= b.seg + 1; k--) push_pt(xz, pb + k);
		*cost = best;
		ok = 1;
	}
	for (size_t i = 0; i < touched.size(); i++) { dist[touched[i]] = INT64_MAX; pline[touched[i]] = -1; pnode[touched[i]] = -1; }
	return ok;
}

static void simplify(const std::vector<int32_t>& pts, int32_t tol, std::vector<char>* keep)
{
	const int n = int(pts.size() / 2);
	keep->assign(n, 0);
	if (n == 0) return;
	(*keep)[0] = (*keep)[n - 1] = 1;
	std::vector<std::pair<int, int> > st; st.push_back(std::make_pair(0, n - 1));
	while (!st.empty()) {
		const int i0 = st.back().first, i1 = st.back().second; st.pop_back();
		if (i1 - i0 < 2) continue;
		const int64_t x0 = pts[2 * i0], z0 = pts[2 * i0 + 1], ex = pts[2 * i1] - x0, ez = pts[2 * i1 + 1] - z0;
		const int64_t len = bob_pr_isqrt(ex * ex + ez * ez);
		int bi = -1; int64_t bv = -1;
		for (int i = i0 + 1; i < i1; i++) {
			const int64_t dx = pts[2 * i] - x0, dz = pts[2 * i + 1] - z0;
			int64_t v;
			if (len > 0) { v = ex * dz - ez * dx; if (v < 0) v = -v; }
			else v = bob_pr_isqrt(dx * dx + dz * dz);
			if (v > bv) { bv = v; bi = i; }
		}
		const int64_t lim = len > 0 ? int64_t(tol) * len : int64_t(tol);
		if (bi >= 0 && bv > lim) { (*keep)[bi] = 1; st.push_back(std::make_pair(bi, i1)); st.push_back(std::make_pair(i0, bi)); }
	}
}

void bob_pr_route(const BobPrWp* in, int n, std::vector<BobPrOut>* out)
{
	out->clear(); out->resize(n);
	for (int i = 0; i < n; i++) { BobPrOut& o = (*out)[i]; o.x = in[i].x; o.z = in[i].z; o.moved = 0; o.dist = 0; o.line = -1; o.bridge = 0; o.pathed = 0; }
	if (n <= 0 || s_load_state <= 0) return;
	const int32_t lim = bob_pr_limit_cm();
	std::vector<std::vector<BobPrHit> > st(n);
	for (int i = 0; i < n; i++) {
		BobPrHit h[KCAND]; int k = in[i].movable ? bob_pr_candidates(in[i].x, in[i].z, lim, h, KCAND) : 0;
		for (int j = 0; j < k; j++) st[i].push_back(h[j]);
		if (k == 0) { BobPrHit s; s.x = in[i].x; s.z = in[i].z; s.line = -1; s.seg = 0; s.d2 = 0; s.dist = 0; s.bridge = 0; s.cls = 0; st[i].push_back(s); }
	}
	std::vector<std::vector<int64_t> > cost(n);
	std::vector<std::vector<int> > back(n);
	for (size_t j = 0; j < st[0].size(); j++) { cost[0].push_back(SNAPW * int64_t(st[0][j].dist)); back[0].push_back(-1); }
	std::vector<int32_t> tmp;
	for (int i = 1; i < n; i++) {
		for (size_t j = 0; j < st[i].size(); j++) {
			const BobPrHit& b = st[i][j];
			int64_t bc = INT64_MAX; int bp = 0;
			for (size_t p = 0; p < st[i - 1].size(); p++) {
				const BobPrHit& a = st[i - 1][p];
				const int64_t dx = int64_t(b.x) - a.x, dz = int64_t(b.z) - a.z, straight = bob_pr_isqrt(dx * dx + dz * dz);
				int64_t step = 0;
				if (a.line >= 0 && b.line >= 0) {
					int64_t pc;
					if (bob_pr_path(a, b, 2 * straight + 200000, &tmp, &pc)) step = pc > straight ? pc - straight : 0;
					else step = straight + NOPATH_PEN;
				}
				const int64_t c = cost[i - 1][p] + step;
				if (c < bc) { bc = c; bp = int(p); }
			}
			cost[i].push_back(bc + SNAPW * int64_t(b.dist)); back[i].push_back(bp);
		}
	}
	std::vector<int> pick(n);
	{ int64_t bc = INT64_MAX; int bj = 0;
	  for (size_t j = 0; j < cost[n - 1].size(); j++) if (cost[n - 1][j] < bc) { bc = cost[n - 1][j]; bj = int(j); }
	  pick[n - 1] = bj; for (int i = n - 1; i > 0; i--) pick[i - 1] = back[i][pick[i]]; }
	for (int i = 0; i < n; i++) {
		const BobPrHit& h = st[i][pick[i]];
		BobPrOut& o = (*out)[i];
		if (h.line >= 0) { o.x = h.x; o.z = h.z; o.moved = (h.x != in[i].x || h.z != in[i].z); o.dist = h.dist; o.line = h.line; o.bridge = h.bridge; }
	}
	for (int i = 0; i + 1 < n; i++) {
		const BobPrHit& a = st[i][pick[i]]; const BobPrHit& b = st[i + 1][pick[i + 1]];
		if (a.line < 0 || b.line < 0) continue;
		const int64_t dx = int64_t(b.x) - a.x, dz = int64_t(b.z) - a.z, straight = bob_pr_isqrt(dx * dx + dz * dz);
		int64_t pc;
		if (!bob_pr_path(a, b, 2 * straight + 200000, &tmp, &pc)) continue;
		std::vector<int32_t> full; full.push_back(a.x); full.push_back(a.z);
		full.insert(full.end(), tmp.begin(), tmp.end()); full.push_back(b.x); full.push_back(b.z);
		std::vector<char> keep;
		int32_t tol = SIMPLIFY; int kept;
		for (;;) {
			simplify(full, tol, &keep);
			kept = 0; for (size_t q = 1; q + 1 < keep.size(); q++) kept += keep[q];
			if (kept <= MAXVIA) break;
			tol *= 2;
		}
		BobPrOut& o = (*out)[i];
		o.pathed = 1;
		for (size_t q = 1; q + 1 < keep.size(); q++) if (keep[q]) { o.via.push_back(full[2 * q]); o.via.push_back(full[2 * q + 1]); }
	}
}

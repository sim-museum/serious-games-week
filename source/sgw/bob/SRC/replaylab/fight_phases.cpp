// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <algorithm>
#include <cstdio>
#include <set>

#include "fight_facts_impl.h"

namespace replaylab {
namespace ff {

namespace {

constexpr double ENGAGE_R = 4000.0, MERGE_R = 1500.0, MERGE_CLOSURE = 10.0;
constexpr size_t ENGAGE_GAP = 20, MERGE_GAP = 5, MERGE_LOOKBACK = 8;
constexpr double TURN_R = 2500.0, TURN_MIN = 4.0, TURN_DZ = 600.0, TURN_MIN_S = 8.0;
constexpr size_t TURN_GAP = 3;
constexpr double ANGLES_DIFF = 12.0, ANGLES_GAIN = 15.0;
constexpr double EVEN_E = 150.0, EVEN_ALT = 150.0, EVEN_SPD = 10.0, EVEN_ATA = 15.0;
constexpr double FORM_R_BOMBER = 1500.0, FORM_R_FIGHTER = 1000.0, FORM_HDG = 35.0, FORM_FRAC = 0.6;
constexpr double INTERCEPT_CLOSE = 1200.0;
constexpr double INTERCEPT_R = 2500.0, ESCORT_R = 3000.0, SECTOR_ALT = 300.0;
constexpr size_t INTERCEPT_GAP = 10;
constexpr double INTERCEPT_MIN_S = 6.0, ESCORT_MIN_S = 30.0, ESCORT_FRAC = 0.5;

typedef std::pair<size_t, size_t> Run;

std::vector<Run> runs_of(const std::vector<char>& m, size_t gap) {
    std::vector<Run> out;
    size_t n = m.size(), i = 0;
    while (i < n) {
        if (!m[i]) { i++; continue; }
        size_t a = i, last = i, j = i + 1;
        while (j < n && j - last <= gap + 1) { if (m[j]) last = j; j++; }
        out.push_back({a, last});
        i = last + 1;
    }
    return out;
}

struct DSU {
    std::vector<size_t> p;
    explicit DSU(size_t n) : p(n) { for (size_t i = 0; i < n; i++) p[i] = i; }
    size_t f(size_t x) { while (p[x] != x) { p[x] = p[p[x]]; x = p[x]; } return x; }
    void u(size_t a, size_t b) { a = f(a); b = f(b); if (a != b) p[std::max(a, b)] = std::min(a, b); }
};

bool fin(double v) { return std::isfinite(v); }

double median_of(std::vector<double> v) {
    std::vector<double> f;
    for (double x : v) if (fin(x)) f.push_back(x);
    if (f.empty()) return NaN;
    std::sort(f.begin(), f.end());
    size_t n = f.size();
    return n % 2 ? f[n / 2] : 0.5 * (f[n / 2 - 1] + f[n / 2]);
}
double mean_of(const std::vector<double>& v) {
    double s = 0; int n = 0;
    for (double x : v) if (fin(x)) { s += x; n++; }
    return n ? s / n : NaN;
}

std::string idpair_obj(const std::string& a, double va, const std::string& b, double vb, int dec) {
    Obj o; o.n(a, va, dec).n(b, vb, dec); return o.str();
}
std::string idpair_str(const std::string& a, const std::string& va, const std::string& b, const std::string& vb) {
    Obj o; o.s(a, va).s(b, vb); return o.str();
}

struct Unit { std::string id; std::string side; std::vector<const AC*> members; };

bool unit_state(const Unit& u, size_t k, double* cx, double* cy, double* cz, double* vx, double* vy) {
    double sx = 0, sy = 0, sz = 0, svx = 0, svy = 0; int n = 0;
    for (const AC* m : u.members) if (m->at(k)) { sx += m->x[k]; sy += m->y[k]; sz += m->z[k]; if (fin(m->vx[k])) { svx += m->vx[k]; svy += m->vy[k]; } n++; }
    if (!n) return false;
    *cx = sx / n; *cy = sy / n; *cz = sz / n; *vx = svx / n; *vy = svy / n;
    return true;
}

std::vector<Unit> detect_formations(Ctx& cx) {
    const Scene& sc = *cx.sc;
    size_t n = sc.ac.size();
    DSU d(n);
    for (size_t i = 0; i < n; i++) for (size_t j = i + 1; j < n; j++) {
        const AC &a = *sc.ac[i], &b = *sc.ac[j];
        if (a.side.empty() || a.side != b.side || a.bomber() != b.bomber()) continue;
        double R = a.bomber() ? FORM_R_BOMBER : FORM_R_FIGHTER;
        int co = 0, ok = 0;
        for (size_t k = 0; k < sc.K; k += 5) {
            if (!a.at(k) || !b.at(k)) continue;
            co++;
            double hd = heading_diff_deg(a, b, k);
            if (range2(a, b, k) < R && fin(hd) && hd < FORM_HDG) ok++;
        }
        if (co >= 6 && ok >= FORM_FRAC * co) d.u(i, j);
    }
    std::map<size_t, std::vector<size_t>> comp;
    for (size_t i = 0; i < n; i++) comp[d.f(i)].push_back(i);
    struct Form { std::vector<size_t> mem; size_t k0, k1; };
    std::vector<Form> forms;
    for (auto& kv : comp) {
        if (kv.second.size() < 2) continue;
        Form f; f.mem = kv.second; f.k0 = sc.K; f.k1 = 0;
        for (size_t k = 0; k < sc.K; k++) {
            int present = 0;
            for (size_t m : f.mem) if (sc.ac[m]->at(k)) present++;
            if (present >= 2) { f.k0 = std::min(f.k0, k); f.k1 = std::max(f.k1, k); }
        }
        if (f.k0 <= f.k1) forms.push_back(f);
    }
    std::sort(forms.begin(), forms.end(), [&](const Form& a, const Form& b) { if (a.k0 != b.k0) return a.k0 < b.k0; return id_less(sc.ac[a.mem[0]]->id, sc.ac[b.mem[0]]->id); });
    std::vector<Unit> bomber_units;
    std::set<std::string> in_formation;
    int fid = 0;
    for (const Form& f : forms) {
        fid++;
        std::string name = "F" + std::to_string(fid);
        size_t kmid = (f.k0 + f.k1) / 2;
        size_t kbest = kmid; int pbest = -1;
        for (long dk = 0; dk <= (long)(f.k1 - f.k0); dk++) for (int sg : {1, -1}) {
            long k = (long)kmid + sg * dk;
            if (k < (long)f.k0 || k > (long)f.k1) continue;
            int p = 0;
            for (size_t m : f.mem) if (sc.ac[m]->at((size_t)k)) p++;
            if (p > pbest) { pbest = p; kbest = (size_t)k; }
        }
        double hx = 0, hy = 0;
        for (size_t m : f.mem) if (sc.ac[m]->at(kbest) && fin(sc.ac[m]->vx[kbest])) { hx += sc.ac[m]->vx[kbest]; hy += sc.ac[m]->vy[kbest]; }
        double hn = std::hypot(hx, hy);
        if (hn < 1e-6) { hx = 0; hy = 1; hn = 1; }
        hx /= hn; hy /= hn;
        struct P { double along, lat; size_t m; };
        std::vector<P> ps;
        for (size_t m : f.mem) if (sc.ac[m]->at(kbest)) {
            const AC& a = *sc.ac[m];
            ps.push_back({a.x[kbest] * hx + a.y[kbest] * hy, a.x[kbest] * hy - a.y[kbest] * hx, m});
        }
        std::sort(ps.begin(), ps.end(), [&](const P& a, const P& b) { if (a.along != b.along) return a.along > b.along; return id_less(sc.ac[a.m]->id, sc.ac[b.m]->id); });
        size_t lead = ps.empty() ? f.mem[0] : ps[0].m;
        if (!ps.empty()) { double l0 = ps[0].lat; for (auto& q : ps) q.lat -= l0; }
        size_t sz = f.mem.size();
        std::string kind = sz == 2 ? "pair" : (sz == 3 ? "vic" : (sz == 4 ? "four" : (sz < 12 ? "formation" : "large_formation")));
        if (sz == 3 && ps.size() == 3) {
            bool vic = (ps[0].along - ps[1].along > 30.0) && (ps[0].along - ps[2].along > 30.0) && ps[1].lat * ps[2].lat < 0;
            kind = vic ? "vic" : "echelon_or_line";
        }
        std::vector<double> nn;
        for (size_t k = f.k0; k <= f.k1; k += 5)
            for (size_t m : f.mem) {
                if (!sc.ac[m]->at(k)) continue;
                double best = NaN;
                for (size_t o : f.mem) if (o != m && sc.ac[o]->at(k)) { double r = range3(*sc.ac[m], *sc.ac[o], k); if (!fin(best) || r < best) best = r; }
                nn.push_back(best);
            }
        std::vector<std::string> ids;
        for (size_t m : f.mem) ids.push_back(sc.ac[m]->id);
        ids = sorted_ids(ids);
        FactsPhase ph;
        ph.kind = "formation"; ph.t0 = sc.time(f.k0); ph.t1 = sc.time(f.k1); ph.between = ids;
        Obj o;
        o.s("id", name).s("kind", kind).s("side", sc.ac[lead]->side).s("aircraft", sc.ac[lead]->ty.display.empty() ? sc.ac[lead]->raw->name() : sc.ac[lead]->ty.display)
            .s("type_role", sc.ac[lead]->ty.role.empty() ? "UNKNOWN" : sc.ac[lead]->ty.role).raw("members", jarr_s(ids)).s("lead", sc.ac[lead]->id).i("size", (long)sz)
            .n("spacing_m_median", median_of(nn), 0).n("heading_deg", std::fmod(std::atan2(hx, hy) * DEG + 360.0, 360.0), 0)
            .n("t0", ph.t0, 1).n("t1", ph.t1, 1);
        ph.fields_json = o.body();
        cx.phases.push_back(ph);
        for (size_t m : f.mem) { cx.flight_role[sc.ac[m]->id] = {name, m == lead ? "leader" : "wingman"}; in_formation.insert(sc.ac[m]->id); }
        if (sc.ac[lead]->bomber()) { Unit u; u.id = name; u.side = sc.ac[lead]->side; for (size_t m : f.mem) u.members.push_back(sc.ac[m].get()); bomber_units.push_back(u); }
    }
    for (auto& a : sc.ac) if (a->bomber() && !a->side.empty() && !in_formation.count(a->id)) {
        Unit u; u.id = "single:" + a->id; u.side = a->side; u.members.push_back(a.get()); bomber_units.push_back(u);
    }
    return bomber_units;
}

void detect_intercepts(Ctx& cx, const std::vector<Unit>& units) {
    const Scene& sc = *cx.sc;
    for (const Unit& u : units) {
        std::vector<char> alive(sc.K, 0);
        for (size_t k = 0; k < sc.K; k++) for (const AC* m : u.members) if (m->at(k)) { alive[k] = 1; break; }
        for (auto& fp : sc.ac) {
            const AC& F = *fp;
            if (F.bomber() || F.side.empty()) continue;
            std::vector<char> near(sc.K, 0), nearE(sc.K, 0);
            std::vector<double> cdist(sc.K, NaN);
            for (size_t k = 0; k < sc.K; k++) {
                if (!alive[k] || !F.at(k)) continue;
                double dmin = NaN;
                for (const AC* m : u.members) { double r = range3(F, *m, k); if (fin(r) && (!fin(dmin) || r < dmin)) dmin = r; }
                near[k] = fin(dmin) && dmin < INTERCEPT_R;
                double cxx, cyy, czz, vx, vy;
                if (unit_state(u, k, &cxx, &cyy, &czz, &vx, &vy)) { cdist[k] = std::hypot(F.x[k] - cxx, F.y[k] - cyy); nearE[k] = cdist[k] < ESCORT_R; }
            }
            if (F.side != u.side) {
                for (const Run& r : runs_of(near, INTERCEPT_GAP)) {
                    if ((double)(r.second - r.first) * DT < INTERCEPT_MIN_S) continue;
                    size_t a = r.first;
                    double cxx, cyy, czz, vx, vy;
                    if (!unit_state(u, a, &cxx, &cyy, &czz, &vx, &vy)) continue;
                    double hn = std::hypot(vx, vy);
                    double hx = hn > 1e-6 ? vx / hn : 0, hy = hn > 1e-6 ? vy / hn : 1;
                    double dx = F.x[a] - cxx, dy = F.y[a] - cyy;
                    double theta = std::atan2(hx * dy - hy * dx, dx * hx + dy * hy) * DEG;
                    std::string sector = std::fabs(theta) < 45 ? "ahead" : (std::fabs(theta) > 135 ? "astern" : (theta > 0 ? "beam_left" : "beam_right"));
                    double dz = F.z[a] - czz;
                    std::string alt = dz > SECTOR_ALT ? "above" : (dz < -SECTOR_ALT ? "below" : "level");
                    double best = NaN; size_t kb = a;
                    for (size_t k = r.first; k <= r.second; k++) {
                        if (!F.at(k)) continue;
                        for (const AC* m : u.members) { double rr = range3(F, *m, k); if (fin(rr) && (!fin(best) || rr < best)) { best = rr; kb = k; } }
                    }
                    std::vector<std::string> esc;
                    for (auto& g : sc.ac) if (g->id != F.id && !g->bomber() && g->side == u.side && g->at(a)) {
                        if (std::hypot(g->x[a] - cxx, g->y[a] - cyy) < ESCORT_R) esc.push_back(g->id);
                    }
                    bool escorted_before = !esc.empty();
                    for (size_t k = (a >= 60 ? a - 60 : 0); k < a && !escorted_before; k++) {
                        double ccx, ccy, ccz, wx, wy;
                        if (!unit_state(u, k, &ccx, &ccy, &ccz, &wx, &wy)) continue;
                        for (auto& g : sc.ac) if (g->id != F.id && !g->bomber() && g->side == u.side && g->at(k) && std::hypot(g->x[k] - ccx, g->y[k] - ccy) < ESCORT_R) { escorted_before = true; break; }
                    }
                    std::set<std::string> mem; for (const AC* m : u.members) mem.insert(m->id);
                    long hits_on = 0; std::set<std::string> hit_members;
                    for (const Hit& h : *cx.hits) if (h.shooter == F.id && mem.count(h.target) && h.t >= sc.time(r.first) - 0.5 && h.t <= sc.time(r.second) + 3.0) { hits_on++; hit_members.insert(h.target); }
                    if (!(best < INTERCEPT_CLOSE) && hits_on == 0) continue;
                    std::vector<std::string> mids; for (auto& m : mem) mids.push_back(m);
                    FactsPhase ph;
                    ph.kind = "intercept"; ph.t0 = sc.time(r.first); ph.t1 = sc.time(r.second);
                    std::string closest_id = "UNKNOWN";
                    { double bd = NaN; for (const AC* m : u.members) { double rr = range3(F, *m, kb); if (fin(rr) && (!fin(bd) || rr < bd)) { bd = rr; closest_id = m->id; } } }
                    ph.between = {F.id};
                    if (closest_id != "UNKNOWN") ph.between.push_back(closest_id);
                    ph.between = sorted_ids(ph.between);
                    Obj o;
                    o.s("attacker", F.id).s("attacker_side", F.side).s("target_unit", u.id).i("target_size", (long)mids.size()).s("closest_member", closest_id)
                        .s("approach_sector", sector).n("bearing_from_unit_nose_deg", theta, 0).s("altitude_vs_unit", alt).n("altitude_diff_m", dz, 0)
                        .n("closest_m", best, 0).n("t_closest_s", sc.time(kb), 1).i("hits_on_unit", hits_on).i("unit_members_hit", (long)hit_members.size())
                        .raw("escorts_at_start", jarr_s(sorted_ids(esc))).b("escort_within_60s_before", escorted_before);
                    ph.fields_json = o.body();
                    cx.phases.push_back(ph);
                    if (!escorted_before) {
                        char b[200];
                        std::snprintf(b, sizeof b, "%s attacked %s at %.0f s with no %s fighter within %.0f m of it in the recorded part of the 60 s before", F.id.c_str(), u.id.c_str(), sc.time(r.first), u.side.c_str(), ESCORT_R);
                        cx.flags.push_back(b);
                    }
                }
            } else if (F.side == u.side) {
                size_t both = 0, close = 0, first = sc.K, last = 0;
                std::vector<double> ds;
                for (size_t k = 0; k < sc.K; k++) if (alive[k] && F.at(k)) { both++; if (nearE[k]) { close++; first = std::min(first, k); last = k; ds.push_back(cdist[k]); } }
                if ((double)both * DT >= ESCORT_MIN_S && close >= ESCORT_FRAC * both) {
                    FactsPhase ph;
                    ph.kind = "escort"; ph.t0 = sc.time(first); ph.t1 = sc.time(last); ph.between = {F.id};
                    Obj o;
                    o.s("escort", F.id).s("unit", u.id).n("mean_distance_m", mean_of(ds), 0).n("fraction_within_3km", (double)close / (double)both, 2);
                    ph.fields_json = o.body();
                    cx.phases.push_back(ph);
                }
            }
        }
    }
}

struct Ep { size_t i, j, a, b; };

std::string who(const std::string& ida, double va, const std::string& idb, double vb, double even) {
    if (!fin(va) || !fin(vb)) return "UNKNOWN";
    if (std::fabs(va - vb) < even) return "even";
    return va > vb ? ida : idb;
}

void detect_engagements(Ctx& cx) {
    const Scene& sc = *cx.sc;
    size_t n = sc.ac.size();
    std::vector<size_t> fighters;
    for (size_t i = 0; i < n; i++) if (!sc.ac[i]->bomber() && !sc.ac[i]->side.empty()) fighters.push_back(i);
    std::vector<Ep> eps;
    for (size_t x = 0; x < fighters.size(); x++) for (size_t y = x + 1; y < fighters.size(); y++) {
        size_t i = fighters[x], j = fighters[y];
        const AC &A = *sc.ac[i], &B = *sc.ac[j];
        if (!opposed(A, B)) continue;
        std::vector<char> in(sc.K, 0);
        std::vector<double> r(sc.K, NaN);
        bool any = false;
        for (size_t k = 0; k < sc.K; k++) { r[k] = range3(A, B, k); if (fin(r[k]) && r[k] < ENGAGE_R) { in[k] = 1; any = true; } }
        if (!any) continue;
        for (const Run& run : runs_of(in, ENGAGE_GAP)) {
            double mn = 1e18;
            for (size_t k = run.first; k <= run.second; k++) if (fin(r[k])) mn = std::min(mn, r[k]);
            if (mn < MERGE_R) eps.push_back({i, j, run.first, run.second});
        }
    }
    if (eps.empty()) return;
    DSU d(eps.size());
    for (size_t p = 0; p < eps.size(); p++) for (size_t q = p + 1; q < eps.size(); q++) {
        const Ep &a = eps[p], &b = eps[q];
        bool share = a.i == b.i || a.i == b.j || a.j == b.i || a.j == b.j;
        bool overlap = a.a <= b.b + 10 && b.a <= a.b + 10;
        if (share && overlap) d.u(p, q);
    }
    struct Group { std::vector<size_t> eps; size_t a, b; std::set<size_t> mem; };
    std::map<size_t, Group> groups;
    for (size_t p = 0; p < eps.size(); p++) {
        Group& g = groups[d.f(p)];
        if (g.eps.empty()) { g.a = eps[p].a; g.b = eps[p].b; }
        g.eps.push_back(p);
        g.a = std::min(g.a, eps[p].a); g.b = std::max(g.b, eps[p].b);
        g.mem.insert(eps[p].i); g.mem.insert(eps[p].j);
    }
    std::vector<Group> gl;
    for (auto& kv : groups) gl.push_back(kv.second);
    std::sort(gl.begin(), gl.end(), [&](const Group& a, const Group& b) { if (a.a != b.a) return a.a < b.a; return id_less(sc.ac[*a.mem.begin()]->id, sc.ac[*b.mem.begin()]->id); });
    int eid = 0;
    for (const Group& g : gl) {
        eid++;
        Eng e;
        e.id = "E" + std::to_string(eid);
        e.t0 = sc.time(g.a); e.t1 = sc.time(g.b);
        std::vector<std::string> ids;
        for (size_t m : g.mem) ids.push_back(sc.ac[m]->id);
        e.members = sorted_ids(ids);
        std::set<size_t> starters;
        for (size_t p : g.eps) if (eps[p].a <= g.a + 15) { starters.insert(eps[p].i); starters.insert(eps[p].j); }
        std::map<std::string, std::vector<double>> salt, sspd, sen, sata;
        Obj st;
        for (const std::string& id : e.members) {
            size_t mi = 0;
            for (size_t m : g.mem) if (sc.ac[m]->id == id) mi = m;
            if (!starters.count(mi)) continue;
            const AC& A = *sc.ac[mi];
            size_t k = g.a;
            while (k <= g.b && !A.at(k)) k++;
            if (k > g.b) continue;
            double best = NaN;
            for (size_t m2 : starters) {
                const AC& B = *sc.ac[m2];
                if (!opposed(A, B) || !B.at(k)) continue;
                double ata = ata_deg(A, B, k);
                if (fin(ata) && (!fin(best) || ata < best)) best = ata;
            }
            Obj s; s.n("alt_m", A.z[k], 0).n("tas_ms", A.spd[k], 0).n("energy_m", A.es[k], 0).n("ata_to_nearest_opponent_deg", best, 0);
            st.raw(id, s.str());
            salt[A.side].push_back(A.z[k]); sspd[A.side].push_back(A.spd[k]); sen[A.side].push_back(A.es[k]); sata[A.side].push_back(best);
        }
        std::string adv_alt = "UNKNOWN", adv_spd = "UNKNOWN", adv_en = "UNKNOWN", adv_pos = "UNKNOWN";
        if (salt.size() == 2) {
            auto it = salt.begin(); std::string s1 = it->first; ++it; std::string s2 = it->first;
            adv_alt = who(s1, mean_of(salt[s1]), s2, mean_of(salt[s2]), EVEN_ALT);
            adv_spd = who(s1, mean_of(sspd[s1]), s2, mean_of(sspd[s2]), EVEN_SPD);
            adv_en = who(s1, mean_of(sen[s1]), s2, mean_of(sen[s2]), EVEN_E);
            double p1 = mean_of(sata[s1]), p2 = mean_of(sata[s2]);
            if (fin(p1) && fin(p2)) adv_pos = std::fabs(p1 - p2) < EVEN_ATA ? "even" : (p1 < p2 ? s1 : s2);
        }
        Obj adv; adv.s("altitude", adv_alt).s("speed", adv_spd).s("energy", adv_en).s("position", adv_pos);
        Obj f; f.raw("start_state", st.str()).raw("advantage_at_start", adv.str());
        e.fields_json = f.body();
        cx.engagements.push_back(e);

        for (size_t p : g.eps) {
            const Ep& ep = eps[p];
            const AC* pa = sc.ac[ep.i].get();
            const AC* pb = sc.ac[ep.j].get();
            if (id_less(pb->id, pa->id)) std::swap(pa, pb);
            const AC &A = *pa, &B = *pb;
            std::vector<double> r(sc.K, NaN);
            for (size_t k = ep.a; k <= ep.b; k++) r[k] = range3(A, B, k);
            std::vector<char> inm(sc.K, 0);
            for (size_t k = ep.a; k <= ep.b; k++) inm[k] = fin(r[k]) && r[k] < MERGE_R;
            for (const Run& run : runs_of(inm, MERGE_GAP)) {
                size_t k0 = run.first, kp = k0;
                for (size_t k = run.first; k <= run.second; k++) if (fin(r[k]) && r[k] < r[kp]) kp = k;
                size_t kb = k0 >= ep.a + MERGE_LOOKBACK ? k0 - MERGE_LOOKBACK : ep.a;
                double closure = k0 > kb && fin(r[kb]) ? (r[kb] - r[k0]) / ((double)(k0 - kb) * DT) : NaN;
                bool boundary = k0 == ep.a;
                if (fin(closure) && closure <= MERGE_CLOSURE && !boundary) continue;
                FactsPhase ph;
                ph.kind = "merge"; ph.t0 = sc.time(k0); ph.t1 = sc.time(kp); ph.between = {A.id, B.id};
                ph.confidence = (boundary || !fin(closure)) ? "low" : "high";
                double hd = heading_diff_deg(A, B, k0);
                std::string geo = !fin(hd) ? "UNKNOWN" : (hd > 135 ? "head_on" : (hd > 45 ? "crossing" : "same_direction"));
                Obj o;
                o.n("range_m_start", fin(r[kb]) ? r[kb] : r[k0], 0).n("closure_ms", closure, 0).n("range_min_m", r[kp], 0).n("t_closest_s", sc.time(kp), 1)
                    .s("geometry", geo).n("heading_diff_deg", hd, 0).n("alt_m", 0.5 * (A.z[kp] + B.z[kp]), 0).n("alt_diff_m_first_minus_second", A.z[k0] - B.z[k0], 0)
                    .raw("tas_ms", idpair_obj(A.id, A.spd[k0], B.id, B.spd[k0], 0));
                if (boundary) o.s("note", "the pair was already inside merge range when the engagement started; the approach is not in the recording window");
                ph.fields_json = o.body();
                cx.phases.push_back(ph);
                size_t ka = kp >= ep.a + 20 ? kp - 20 : ep.a, ke = std::min(ep.b, kp + 40);
                while (ke > kp && !(fin(A.es[ke]) && fin(B.es[ke]))) ke--;
                if (fin(A.es[ka]) && fin(B.es[ka]) && fin(A.es[kp]) && fin(B.es[kp]) && fin(A.es[ke]) && fin(B.es[ke])) {
                    double d0 = A.es[kp] - B.es[kp], d1 = A.es[ke] - B.es[ke];
                    std::string adv_m = std::fabs(d0) < EVEN_E ? "even" : (d0 > 0 ? A.id : B.id);
                    std::string evo;
                    if (adv_m == "even") evo = std::fabs(d1) >= EVEN_E ? "advantage_to_" + (d1 > 0 ? A.id : B.id) : "steady";
                    else {
                        double sg = d0 > 0 ? 1 : -1, e1 = d1 * sg;
                        if (e1 <= -EVEN_E) evo = "reversed";
                        else if (e1 < EVEN_E) evo = "lost";
                        else if (e1 > std::fabs(d0) + 75) evo = "grew";
                        else if (e1 < std::fabs(d0) - 75) evo = "shrank";
                        else evo = "steady";
                    }
                    FactsPhase pe;
                    pe.kind = "energy_fight"; pe.t0 = sc.time(ka); pe.t1 = sc.time(ke); pe.between = {A.id, B.id};
                    Obj q;
                    q.raw("e_m_start", idpair_obj(A.id, A.es[ka], B.id, B.es[ka], 0)).raw("e_m_merge", idpair_obj(A.id, A.es[kp], B.id, B.es[kp], 0))
                        .raw("e_m_end", idpair_obj(A.id, A.es[ke], B.id, B.es[ke], 0)).s("advantage_at_merge", adv_m).n("delta_m_merge_first_minus_second", d0, 0)
                        .n("delta_m_end_first_minus_second", d1, 0).s("evolution", evo).n("t_merge_s", sc.time(kp), 1);
                    pe.fields_json = q.body();
                    cx.phases.push_back(pe);
                    if (adv_m != "even") {
                        const AC& lo = d0 > 0 ? B : A; const AC& hi = d0 > 0 ? A : B;
                        char b[220];
                        std::snprintf(b, sizeof b, "%s entered the merge at %.0f s %.0f m of specific energy below %s", lo.id.c_str(), sc.time(kp), std::fabs(d0), hi.id.c_str());
                        cx.flags.push_back(b);
                    }
                }
            }
            std::vector<char> tm(sc.K, 0);
            for (size_t k = ep.a; k <= ep.b; k++) {
                if (!A.at(k) || !B.at(k) || !fin(A.turn[k]) || !fin(B.turn[k])) continue;
                if (r[k] < TURN_R && std::fabs(A.turn[k]) >= TURN_MIN && std::fabs(B.turn[k]) >= TURN_MIN && std::fabs(A.z[k] - B.z[k]) < TURN_DZ) tm[k] = 1;
            }
            for (const Run& run : runs_of(tm, TURN_GAP)) {
                if ((double)(run.second - run.first) * DT < TURN_MIN_S) continue;
                size_t a = run.first, b = run.second, cnt = b - a + 1, q = std::max<size_t>(2, cnt / 4);
                std::vector<double> ta, tb, sa, sb, ataA0, ataB0, ataA1, ataB1, hds, dzs;
                for (size_t k = a; k <= b; k++) {
                    if (!tm[k]) continue;
                    ta.push_back(std::fabs(A.turn[k])); tb.push_back(std::fabs(B.turn[k])); sa.push_back(A.turn[k]); sb.push_back(B.turn[k]);
                    hds.push_back(heading_diff_deg(A, B, k)); dzs.push_back(A.z[k] - B.z[k]);
                    if (k < a + q) { ataA0.push_back(ata_deg(A, B, k)); ataB0.push_back(ata_deg(B, A, k)); }
                    if (k + q > b) { ataA1.push_back(ata_deg(A, B, k)); ataB1.push_back(ata_deg(B, A, k)); }
                }
                double a0 = mean_of(ataA0), b0 = mean_of(ataB0), a1 = mean_of(ataA1), b1 = mean_of(ataB1);
                std::string angles = "UNKNOWN", gained = "UNKNOWN";
                if (fin(a1) && fin(b1)) angles = std::fabs(a1 - b1) >= ANGLES_DIFF ? (a1 < b1 ? A.id : B.id) : "neither";
                if (fin(a0) && fin(b0) && fin(a1) && fin(b1)) {
                    double ch = (a1 - b1) - (a0 - b0);
                    gained = ch >= ANGLES_GAIN ? B.id : (ch <= -ANGLES_GAIN ? A.id : "neither");
                }
                double ma = mean_of(sa), mb = mean_of(sb);
                std::string da = ma > 0 ? "right" : "left", db = mb > 0 ? "right" : "left";
                FactsPhase ph;
                ph.kind = "turn_fight"; ph.t0 = sc.time(a); ph.t1 = sc.time(b); ph.between = {A.id, B.id};
                ph.confidence = (double)(b - a) * DT >= 15.0 ? "high" : "low";
                size_t ks = a, ke = b;
                while (ks < ke && !(fin(A.es[ks]) && fin(B.es[ks]))) ks++;
                while (ke > ks && !(fin(A.es[ke]) && fin(B.es[ke]))) ke--;
                Obj o;
                o.raw("turn_rate_degs", idpair_obj(A.id, mean_of(ta), B.id, mean_of(tb), 1)).raw("turn_direction", idpair_str(A.id, da, B.id, db))
                    .s("rotation", da == db ? "same_direction" : "opposite_directions")
                    .raw("ata_deg_start", idpair_obj(A.id, a0, B.id, b0, 0)).raw("ata_deg_end", idpair_obj(A.id, a1, B.id, b1, 0))
                    .s("who_has_angles", angles).s("angles_gained_by", gained)
                    .raw("e_m_start", idpair_obj(A.id, A.es[ks], B.id, B.es[ks], 0)).raw("e_m_end", idpair_obj(A.id, A.es[ke], B.id, B.es[ke], 0))
                    .n("range_m_start", r[a], 0).n("range_m_end", r[b], 0).n("aspect_deg_median", median_of(hds), 0).n("alt_diff_m_median_first_minus_second", median_of(dzs), 0);
                ph.fields_json = o.body();
                cx.phases.push_back(ph);
            }
        }
    }
}

}

void detect_phases(Ctx& cx) {
    std::vector<Unit> units = detect_formations(cx);
    detect_intercepts(cx, units);
    detect_engagements(cx);
}

}
}

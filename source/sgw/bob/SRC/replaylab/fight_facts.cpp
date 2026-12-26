// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "fight_facts.h"

#include <algorithm>
#include <cstdio>
#include <cstdlib>
#include <set>

#include "fight_facts_impl.h"

namespace replaylab {
namespace ff {

std::string jstr(const std::string& s) {
    std::string o = "\"";
    for (unsigned char c : s) {
        if (c == '"') o += "\\\"";
        else if (c == '\\') o += "\\\\";
        else if (c == '\n') o += "\\n";
        else if (c == '\r') o += "\\r";
        else if (c == '\t') o += "\\t";
        else if (c < 0x20) { char b[8]; std::snprintf(b, sizeof b, "\\u%04x", c); o += b; }
        else o += (char)c;
    }
    return o + "\"";
}
std::string jnum(double v, int dec) {
    if (!std::isfinite(v)) return "\"UNKNOWN\"";
    char b[64];
    std::snprintf(b, sizeof b, "%.*f", dec, v);
    std::string s = b;
    bool zero = true;
    for (char c : s) if (c >= '1' && c <= '9') zero = false;
    if (zero && s[0] == '-') s = s.substr(1);
    return s;
}
std::string Obj::body() const {
    std::string o;
    for (size_t i = 0; i < kv.size(); i++) { if (i) o += ","; o += jstr(kv[i].first) + ":" + kv[i].second; }
    return o;
}
std::string jarr_s(const std::vector<std::string>& v) {
    std::string o = "[";
    for (size_t i = 0; i < v.size(); i++) { if (i) o += ","; o += jstr(v[i]); }
    return o + "]";
}

static long long hexkey(const std::string& s) {
    if (s.empty() || s.size() > 15) return -1;
    long long v = 0;
    for (char ch : s) {
        int d = ch >= '0' && ch <= '9' ? ch - '0' : (ch >= 'a' && ch <= 'f' ? ch - 'a' + 10 : (ch >= 'A' && ch <= 'F' ? ch - 'A' + 10 : -1));
        if (d < 0) return -1;
        v = v * 16 + d;
    }
    return v;
}
bool id_less(const std::string& a, const std::string& b) {
    long long x = hexkey(a), y = hexkey(b);
    if (x >= 0 && y >= 0 && x != y) return x < y;
    if ((x >= 0) != (y >= 0)) return x >= 0;
    return a < b;
}
std::vector<std::string> sorted_ids(std::vector<std::string> v) {
    std::sort(v.begin(), v.end(), id_less);
    return v;
}
static std::string lc(std::string s) { for (auto& c : s) if (c >= 'A' && c <= 'Z') c = (char)(c - 'A' + 'a'); return s; }

long Scene::index(double t) const {
    if (K == 0) return -1;
    long k = (long)std::floor((t - t_start) / DT + 0.5);
    return std::max(0L, std::min((long)K - 1, k));
}
AC* Scene::find(const std::string& id) const {
    for (auto& a : ac) if (a->id == id) return a.get();
    return nullptr;
}

static bool build_scene(const Recording& rec, const FactsOptions& opt, Scene& sc) {
    sc.rec = &rec;
    std::vector<RawObject*> air = rec.aircraft();
    std::vector<RawObject*> objs;
    for (RawObject* o : air) {
        if (o->prop("Type").compare(0, 3, "Air") != 0 && aircraft_type(o->name()).key.empty()) continue;
        if (o->t.size() >= 3) objs.push_back(o); else sc.skipped++;
    }
    std::sort(objs.begin(), objs.end(), [](RawObject* a, RawObject* b) { return id_less(a->id, b->id); });
    double tmin = 1e300, tmax = -1e300;
    for (RawObject* o : objs) { tmin = std::min(tmin, o->t.front()); tmax = std::max(tmax, o->t.back()); }
    if (objs.empty()) return false;
    sc.t_start = std::max(tmin, opt.from_s);
    sc.t_end = std::min(tmax, opt.to_s);
    if (sc.t_end < sc.t_start) return false;
    sc.K = (size_t)std::floor((sc.t_end - sc.t_start) / DT + 1e-9) + 1;
    std::pair<double, double> origin(rec.ref_lon, rec.ref_lat);
    for (RawObject* o : objs) {
        auto a = std::make_unique<AC>();
        a->raw = o; a->id = o->id;
        a->call = o->prop("CallSign").empty() ? o->name() : o->prop("CallSign");
        a->ty = aircraft_type(o->name());
        a->side = combat_side_of(*o);
        a->player = lc(o->prop("Pilot")) == "player";
        a->first_t = o->t.front(); a->last_t = o->has_removed ? std::min(o->removed_at, o->t.back()) : o->t.back();
        if (o->t.size() >= 3) {
            try { a->tr = std::make_unique<Track>(*o, &origin, 0.5); } catch (...) { a->tr.reset(); }
        }
        size_t K = sc.K;
        for (auto* v : {&a->x, &a->y, &a->z, &a->vx, &a->vy, &a->vz, &a->spd, &a->turn, &a->es, &a->ias}) v->assign(K, NaN);
        if (a->tr) {
            const Track& tr = *a->tr;
            const bool hasIas = tr.has("IAS");
            for (size_t k = 0; k < K; k++) {
                double t = sc.time(k);
                if (t < a->first_t - 1e-9 || t > a->last_t + 1e-9) continue;
                double gs = tr.at("gs", t), crs = tr.at("course", t), vs = tr.at("vs", t), tas = tr.at("tas", t);
                a->x[k] = tr.at("x", t); a->y[k] = tr.at("y", t); a->z[k] = tr.at("alt", t);
                a->vx[k] = gs * std::sin(crs * RAD); a->vy[k] = gs * std::cos(crs * RAD); a->vz[k] = vs;
                a->spd[k] = tas;
                a->turn[k] = tr.at("turn", t);
                a->es[k] = a->z[k] + tas * tas / (2.0 * G0);
                if (hasIas) a->ias[k] = tr.at("IAS", t);
            }
            std::vector<double> sm(K, NaN);
            for (size_t k = 0; k < K; k++) {
                double s = 0; int n = 0;
                for (long d = -2; d <= 2; d++) {
                    long q = (long)k + d;
                    if (q < 0 || q >= (long)K || !std::isfinite(a->turn[q])) continue;
                    s += a->turn[q]; n++;
                }
                if (n >= 3 && std::isfinite(a->turn[k])) sm[k] = s / n;
            }
            a->turn = sm;
        }
        sc.ac.push_back(std::move(a));
    }
    return true;
}

static bool fin(double v) { return std::isfinite(v); }
double range3(const AC& a, const AC& b, size_t k) {
    if (!a.at(k) || !b.at(k)) return NaN;
    return std::sqrt((a.x[k] - b.x[k]) * (a.x[k] - b.x[k]) + (a.y[k] - b.y[k]) * (a.y[k] - b.y[k]) + (a.z[k] - b.z[k]) * (a.z[k] - b.z[k]));
}
double range2(const AC& a, const AC& b, size_t k) {
    if (!a.at(k) || !b.at(k)) return NaN;
    return std::hypot(a.x[k] - b.x[k], a.y[k] - b.y[k]);
}
static double angle3(double ax, double ay, double az, double bx, double by, double bz) {
    double na = std::sqrt(ax * ax + ay * ay + az * az), nb = std::sqrt(bx * bx + by * by + bz * bz);
    if (na < 1e-6 || nb < 1e-6) return NaN;
    double c = (ax * bx + ay * by + az * bz) / (na * nb);
    return std::acos(std::max(-1.0, std::min(1.0, c))) * DEG;
}
double ata_deg(const AC& a, const AC& b, size_t k) {
    if (!a.at(k) || !b.at(k) || !fin(a.vx[k]) || !fin(a.vz[k])) return NaN;
    if (std::sqrt(a.vx[k] * a.vx[k] + a.vy[k] * a.vy[k] + a.vz[k] * a.vz[k]) < 20.0) return NaN;
    return angle3(a.vx[k], a.vy[k], a.vz[k], b.x[k] - a.x[k], b.y[k] - a.y[k], b.z[k] - a.z[k]);
}
double heading_diff_deg(const AC& a, const AC& b, size_t k) {
    if (!a.at(k) || !b.at(k) || !fin(a.vx[k]) || !fin(b.vx[k])) return NaN;
    if (std::hypot(a.vx[k], a.vy[k]) < 20.0 || std::hypot(b.vx[k], b.vy[k]) < 20.0) return NaN;
    return angle3(a.vx[k], a.vy[k], 0, b.vx[k], b.vy[k], 0);
}
double tail_angle_off_deg(const AC& s, const AC& t, size_t k) {
    if (!s.at(k) || !t.at(k) || !fin(t.vx[k]) || !fin(t.vz[k])) return NaN;
    return angle3(-t.vx[k], -t.vy[k], -t.vz[k], s.x[k] - t.x[k], s.y[k] - t.y[k], s.z[k] - t.z[k]);
}
double deflection_deg(const AC& s, const AC& t, size_t k) {
    if (!s.at(k) || !t.at(k) || !fin(t.vx[k]) || !fin(s.vx[k]) || !fin(t.vz[k]) || !fin(s.vz[k])) return NaN;
    double lx = t.x[k] - s.x[k], ly = t.y[k] - s.y[k], lz = t.z[k] - s.z[k];
    double r = std::sqrt(lx * lx + ly * ly + lz * lz);
    if (r < 1.0) return NaN;
    lx /= r; ly /= r; lz /= r;
    double rx = t.vx[k] - s.vx[k], ry = t.vy[k] - s.vy[k], rz = t.vz[k] - s.vz[k];
    double along = rx * lx + ry * ly + rz * lz;
    double px = rx - along * lx, py = ry - along * ly, pz = rz - along * lz;
    double perp = std::sqrt(px * px + py * py + pz * pz);
    const double BULLET_V = 750.0;
    return std::atan2(perp * (r / BULLET_V), r) * DEG;
}
bool opposed(const AC& a, const AC& b) { return !a.side.empty() && !b.side.empty() && a.side != b.side; }

std::vector<Hit> parse_hits(const Recording& rec) {
    std::vector<Hit> out;
    for (const Event& e : rec.events) {
        std::vector<std::string> p;
        size_t a = 0;
        for (;;) { size_t b = e.text.find('|', a); if (b == std::string::npos) { p.push_back(e.text.substr(a)); break; } p.push_back(e.text.substr(a, b - a)); a = b + 1; }
        if (p.size() == 3 && p[0] == "Message" && p[2].compare(0, 7, "hit by ") == 0) out.push_back({e.t, lc(p[1]), lc(p[2].substr(7))});
    }
    std::stable_sort(out.begin(), out.end(), [](const Hit& a, const Hit& b) { return a.t < b.t; });
    return out;
}

}

using namespace ff;

namespace {

struct Burst { std::string shooter; double t0, t1; int rounds; std::vector<const Hit*> hits; };

std::string basename_of(const std::string& p) {
    size_t s = p.find_last_of("/\\");
    return s == std::string::npos ? p : p.substr(s + 1);
}

double median(std::vector<double> v) {
    std::vector<double> f;
    for (double x : v) if (std::isfinite(x)) f.push_back(x);
    if (f.empty()) return NaN;
    std::sort(f.begin(), f.end());
    size_t n = f.size();
    return n % 2 ? f[n / 2] : 0.5 * (f[n / 2 - 1] + f[n / 2]);
}

void build_shots(const Scene& sc, const std::vector<Hit>& hits, Facts& F, std::vector<std::pair<double, std::string>>& outcomes,
                 std::map<std::string, std::vector<std::pair<double, std::string>>>& hit_log) {
    std::vector<Burst> bursts;
    {
        std::map<std::string, std::vector<double>> byp;
        for (RawObject* p : sc.rec->projectiles()) {
            std::string parent = lc(p->prop("Parent"));
            if (parent.empty() || p->t.empty()) continue;
            byp[parent].push_back(p->t.front());
        }
        for (auto& kv : byp) {
            std::vector<double>& ts = kv.second;
            std::sort(ts.begin(), ts.end());
            size_t i = 0;
            while (i < ts.size()) {
                size_t j = i;
                while (j + 1 < ts.size() && ts[j + 1] - ts[j] <= 1.5) j++;
                bursts.push_back({kv.first, ts[i], ts[j], (int)(j - i + 1), {}});
                i = j + 1;
            }
        }
    }
    std::sort(bursts.begin(), bursts.end(), [](const Burst& a, const Burst& b) { if (a.t0 != b.t0) return a.t0 < b.t0; return id_less(a.shooter, b.shooter); });
    std::vector<char> used(hits.size(), 0);
    for (Burst& b : bursts)
        for (size_t h = 0; h < hits.size(); h++)
            if (!used[h] && hits[h].shooter == b.shooter && hits[h].t >= b.t0 - 0.5 && hits[h].t <= b.t1 + 3.0) { used[h] = 1; b.hits.push_back(&hits[h]); }
    {
        std::map<std::string, std::vector<size_t>> orphan;
        for (size_t h = 0; h < hits.size(); h++) if (!used[h]) orphan[hits[h].shooter].push_back(h);
        for (auto& kv : orphan) {
            size_t i = 0;
            auto& v = kv.second;
            while (i < v.size()) {
                size_t j = i;
                while (j + 1 < v.size() && hits[v[j + 1]].t - hits[v[j]].t <= 1.5) j++;
                Burst b{kv.first, hits[v[i]].t, hits[v[j]].t, -1, {}};
                for (size_t q = i; q <= j; q++) b.hits.push_back(&hits[v[q]]);
                bursts.push_back(b);
                i = j + 1;
            }
        }
        std::sort(bursts.begin(), bursts.end(), [](const Burst& a, const Burst& b) { if (a.t0 != b.t0) return a.t0 < b.t0; return id_less(a.shooter, b.shooter); });
    }
    for (const Burst& b : bursts) {
        if (b.t1 < sc.t_start - 1e-9 || b.t0 > sc.t_end + 1e-9) continue;
        AC* sh = sc.find(b.shooter);
        std::map<std::string, int> per;
        for (const Hit* h : b.hits) per[h->target]++;
        std::string target = "UNKNOWN", source = "UNKNOWN";
        int best = 0;
        std::vector<std::string> tids;
        for (auto& kv : per) tids.push_back(kv.first);
        for (auto& id : sorted_ids(tids)) if (per[id] > best) { best = per[id]; target = id; source = "hit_event"; }
        long k = sc.index(b.t0);
        if (target == "UNKNOWN" && sh && k >= 0) {
            double bestr = 1e18;
            for (auto& o : sc.ac) {
                if (o.get() == sh || !opposed(*sh, *o)) continue;
                double r = range3(*sh, *o, (size_t)k), ata = ata_deg(*sh, *o, (size_t)k);
                if (sh->bomber()) {
                    if (o->fighter() && fin(r) && r < 800.0 && r < bestr) { bestr = r; target = o->id; source = "inferred_nearest_to_gunner"; }
                } else if (fin(r) && fin(ata) && r < 1200.0 && ata < 10.0 && r < bestr) { bestr = r; target = o->id; source = "inferred_geometry"; }
            }
        }
        AC* tg = target == "UNKNOWN" ? nullptr : sc.find(target);
        double rng = NaN, ata = NaN, off = NaN, defl = NaN;
        if (sh && tg && k >= 0 && b.t0 >= sc.t_start - 1e-9) {
            rng = range3(*sh, *tg, (size_t)k); ata = ata_deg(*sh, *tg, (size_t)k);
            off = tail_angle_off_deg(*sh, *tg, (size_t)k); defl = deflection_deg(*sh, *tg, (size_t)k);
        }
        FactsShot fs;
        fs.t0 = b.t0; fs.t1 = b.t1; fs.shooter = b.shooter; fs.target = target; fs.hits = (int)b.hits.size();
        Obj o;
        o.n("t", b.t0, 2).n("t_end", b.t1, 2).s("shooter", b.shooter).s("target", target).s("target_source", source);
        if (b.rounds >= 0) o.i("rounds_fired", b.rounds); else o.s("rounds_fired", "UNKNOWN");
        o.i("hits", (long)b.hits.size());
        { Obj ht; for (auto& id : sorted_ids(tids)) ht.i(id, per[id]); o.raw("hits_by_target", ht.str()); }
        o.n("range_m", rng, 0).n("ata_deg", ata, 1).n("angle_off_deg", off, 1).n("deflection_deg", defl, 1);
        o.s("result", b.hits.empty() ? "no_hit_recorded" : "hit");
        fs.fields_json = o.body();
        F.shots.push_back(fs);
        for (auto& id : sorted_ids(tids)) {
            Obj d;
            d.n("t", b.hits.back()->t, 2).s("event", "damage").s("object", id).s("by", b.shooter).s("detail", "hits " + std::to_string(per[id]));
            outcomes.push_back({b.hits.back()->t, d.str()});
        }
    }
    for (const Hit& h : hits) hit_log[h.target].push_back({h.t, h.shooter});
}

}

Facts compute_facts(const Recording& rec, const FactsOptions& opt) {
    Facts F;
    Scene sc;
    bool ok = build_scene(rec, opt, sc);
    std::vector<Hit> hits_all = parse_hits(rec), hits, self_hits;
    for (const Hit& h : hits_all) (h.shooter == h.target ? self_hits : hits).push_back(h);
    Ctx cx;
    cx.sc = &sc; cx.rec = &rec; cx.hits = &hits;
    std::vector<std::pair<double, std::string>> outcomes;
    std::map<std::string, std::vector<std::pair<double, std::string>>> hit_log;
    if (ok) {
        if (sc.skipped) cx.flags.push_back(std::to_string(sc.skipped) + " object(s) with fewer than 3 samples were ignored (damaged or partial lines in the recording)");
        detect_phases(cx);
        build_shots(sc, hits, F, outcomes, hit_log);
    }
    {
        static const char* const ORDER[] = {"formation", "escort", "intercept", "merge", "turn_fight", "energy_fight"};
        auto rank = [](const std::string& k) { for (int i = 0; i < 6; i++) if (k == ORDER[i]) return i; return 9; };
        std::stable_sort(cx.phases.begin(), cx.phases.end(), [&](const FactsPhase& a, const FactsPhase& b) {
            if (a.t0 != b.t0) return a.t0 < b.t0;
            if (rank(a.kind) != rank(b.kind)) return rank(a.kind) < rank(b.kind);
            return a.between < b.between;
        });
        for (size_t i = 0; i < cx.phases.size(); i++) cx.phases[i].id = "P" + std::to_string(i + 1);
        F.phases = cx.phases;
    }
    double dur = ok ? sc.t_end - sc.t_start : 0.0;

    if (ok) {
        for (const Hit& h : self_hits) {
            if (h.t < sc.t_start || h.t > sc.t_end) continue;
            Obj d;
            d.n("t", h.t, 2).s("event", "self_hit").s("object", h.target).s("cause", "UNKNOWN").s("detail", "the sim logged a hit by the aircraft itself (it does this for collisions and ground impact; not gunfire)");
            outcomes.push_back({h.t, d.str()});
        }
        for (auto& a : sc.ac) {
            if (!a->raw->has_removed) continue;
            double tr = a->raw->removed_at;
            if (tr < sc.t_start || tr > sc.t_end - 1.0) continue;
            double lt = -1; std::string by;
            for (auto& h : hit_log[a->id]) if (h.first <= tr + 0.01 && h.first >= tr - 10.0 && h.first >= lt) { lt = h.first; by = h.second; }
            Obj d;
            d.n("t", tr, 2);
            if (lt >= 0) d.s("event", "removed_after_hits").s("object", a->id).s("by", by).s("confidence", "low").s("detail", "removed from the recording within 10 s of a hit; the recording has no kill event");
            else d.s("event", "removed").s("object", a->id).s("cause", "UNKNOWN").s("detail", "removed from the recording with no hit in the 10 s before");
            outcomes.push_back({tr, d.str()});
        }
        for (const Event& e : rec.events) {
            std::string l = lc(e.text);
            if (e.t < sc.t_start || e.t > sc.t_end) continue;
            if (l.find("hit by") != std::string::npos) continue;
            if (l.find("kill") != std::string::npos || l.find("destroy") != std::string::npos || l.find("crash") != std::string::npos || l.find("shot down") != std::string::npos) {
                Obj d; d.n("t", e.t, 2).s("event", "sim_message").s("text", e.text);
                outcomes.push_back({e.t, d.str()});
            }
        }
    }
    std::stable_sort(outcomes.begin(), outcomes.end(), [](const std::pair<double, std::string>& a, const std::pair<double, std::string>& b) { if (a.first != b.first) return a.first < b.first; return a.second < b.second; });

    std::string game = "UNKNOWN";
    if (ok) {
        bool bob = false, ma = false;
        for (auto& a : sc.ac) { if (a->ty.nation == "RAF" || a->ty.nation == "Luftwaffe") bob = true; if (a->ty.key == "sabre" || a->ty.key == "mig") ma = true; }
        game = bob ? "bob" : (ma ? "ma" : "UNKNOWN");
    }
    std::string date = "UNKNOWN";
    { auto it = rec.globals.find("ReferenceTime"); if (it != rec.globals.end() && it->second.size() >= 10) date = it->second.substr(0, 10); }
    std::string player = "UNKNOWN";
    if (ok) for (auto& a : sc.ac) if (a->player) { player = a->id; break; }
    std::string out = "{\n";
    out += "\"schema\":1,\n";
    {
        Obj r;
        r.s("file", opt.file_label.empty() ? basename_of(rec.source) : opt.file_label).s("game", game).s("date", date).n("duration_s", dur, 1).s("player_id", player);
        out += "\"recording\":" + r.str() + ",\n";
        Obj w;
        w.n("from_s", ok ? sc.t_start : NaN, 1).n("to_s", ok ? sc.t_end : NaN, 1);
        out += "\"window\":" + w.str() + ",\n";
    }
    out += "\"combatants\":[";
    if (ok) {
        bool first = true;
        for (auto& a : sc.ac) {
            auto it = cx.flight_role.find(a->id);
            Obj c;
            c.s("id", a->id).s("call", a->call).s("side", a->side.empty() ? "UNKNOWN" : a->side)
                .s("aircraft", a->ty.display.empty() ? a->raw->name() : a->ty.display)
                .s("type_role", a->ty.role.empty() ? "UNKNOWN" : a->ty.role)
                .s("flight", it == cx.flight_role.end() ? "UNKNOWN" : it->second.first)
                .s("role", it == cx.flight_role.end() ? "UNKNOWN" : it->second.second)
                .b("player", a->player).s("fuel_pct_end", "UNKNOWN")
                .n("first_s", a->first_t, 1).n("last_s", a->last_t, 1)
                .raw("removed_at_s", a->raw->has_removed ? jnum(a->raw->removed_at, 2) : "\"UNKNOWN\"");
            out += std::string(first ? "\n" : ",\n") + c.str();
            first = false;
        }
    }
    out += "],\n";
    out += "\"formations\":[";
    {
        bool first = true;
        for (auto& p : F.phases) if (p.kind == "formation") {
            out += std::string(first ? "\n" : ",\n") + "{" + p.fields_json + "}";
            first = false;
        }
    }
    out += "],\n";
    out += "\"engagements\":[";
    for (size_t i = 0; i < cx.engagements.size(); i++) {
        const Eng& e = cx.engagements[i];
        struct Ev { double t; int rank; std::string txt; };
        std::vector<Ev> evs;
        auto member = [&](const std::string& id) { return std::find(e.members.begin(), e.members.end(), id) != e.members.end(); };
        for (auto& p : F.phases) {
            if (p.kind == "formation" || p.kind == "escort" || p.kind == "intercept") continue;
            bool in = false;
            for (auto& b : p.between) if (member(b)) in = true;
            if (in && p.t0 >= e.t0 - 1e-9 && p.t0 <= e.t1 + 1e-9) { Obj o; o.n("t", p.t0, 1).s("what", p.kind).s("ref", p.id); evs.push_back({p.t0, 1, o.str()}); }
        }
        for (size_t s = 0; s < F.shots.size(); s++) {
            const FactsShot& fs = F.shots[s];
            if ((member(fs.shooter) || member(fs.target)) && fs.t0 >= e.t0 - 1e-9 && fs.t0 <= e.t1 + 1e-9) {
                Obj o; o.n("t", fs.t0, 1).s("what", "shot").s("by", fs.shooter).s("at", fs.target).i("hits", fs.hits); evs.push_back({fs.t0, 2, o.str()});
            }
        }
        for (auto& oc : outcomes) {
            double t = std::atof(oc.second.c_str() + 5);
            if (t < e.t0 - 1e-9 || t > e.t1 + 1e-9) continue;
            bool in = false;
            for (auto& m : e.members) if (oc.second.find("\"" + m + "\"") != std::string::npos) in = true;
            if (in) { evs.push_back({t, 3, oc.second}); }
        }
        std::stable_sort(evs.begin(), evs.end(), [](const Ev& a, const Ev& b) { if (a.t != b.t) return a.t < b.t; return a.rank < b.rank; });
        std::string ev = "[";
        for (size_t q = 0; q < evs.size(); q++) { if (q) ev += ","; ev += evs[q].txt; }
        ev += "]";
        out += std::string(i ? ",\n" : "\n") + "{\"id\":" + jstr(e.id) + ",\"t0\":" + jnum(e.t0, 1) + ",\"t1\":" + jnum(e.t1, 1) + ",\"combatants\":" + jarr_s(e.members) +
               (e.fields_json.empty() ? "" : "," + e.fields_json) + ",\"events\":" + ev + "}";
    }
    out += "],\n";
    out += "\"phases\":[";
    {
        bool first = true;
        for (auto& p : F.phases) {
            if (p.kind == "formation") continue;
            out += std::string(first ? "\n" : ",\n") + "{\"id\":" + jstr(p.id) + ",\"t0\":" + jnum(p.t0, 1) + ",\"t1\":" + jnum(p.t1, 1) + ",\"kind\":" + jstr(p.kind) +
                   ",\"between\":" + jarr_s(p.between) + ",\"confidence\":" + jstr(p.confidence) + (p.fields_json.empty() ? "" : "," + p.fields_json) + "}";
            first = false;
        }
    }
    out += "],\n";
    out += "\"shots\":[";
    for (size_t i = 0; i < F.shots.size(); i++) out += std::string(i ? ",\n" : "\n") + "{" + F.shots[i].fields_json + "}";
    out += "],\n";
    out += "\"outcomes\":[";
    for (size_t i = 0; i < outcomes.size(); i++) out += std::string(i ? ",\n" : "\n") + outcomes[i].second;
    out += "],\n";
    out += "\"telemetry_summary\":{";
    if (ok) {
        bool first = true;
        for (auto& a : sc.ac) {
            double maxg = NaN, minias = NaN, zlo = NaN, zhi = NaN, drop = NaN, runmax = -1e300;
            if (a->tr) {
                for (size_t k = 0; k < sc.K; k++) {
                    if (!a->at(k)) continue;
                    double g = a->tr->at("g", sc.time(k));
                    if (fin(g) && (!fin(maxg) || g > maxg)) maxg = g;
                    if (fin(a->ias[k]) && (!fin(minias) || a->ias[k] < minias)) minias = a->ias[k];
                    if (!fin(zlo) || a->z[k] < zlo) zlo = a->z[k];
                    if (!fin(zhi) || a->z[k] > zhi) zhi = a->z[k];
                    if (fin(a->es[k])) { runmax = std::max(runmax, a->es[k]); if (!fin(drop) || runmax - a->es[k] > drop) drop = runmax - a->es[k]; }
                }
            }
            Obj t;
            t.n("max_g", maxg, 1).n("min_ias_ms", minias, 0).raw("alt_m", "[" + jnum(zlo, 0) + "," + jnum(zhi, 0) + "]").n("energy_loss_m", drop, 0);
            out += std::string(first ? "\n" : ",\n") + jstr(a->id) + ":" + t.str();
            first = false;
        }
    }
    out += "},\n";
    std::vector<std::string> flags = cx.flags;
    for (auto& s : F.shots) if (s.hits == 0 && s.target == "UNKNOWN") flags.push_back("shot by " + s.shooter + " at " + jnum(s.t0, 1) + " s: no target can be named (no hit, nothing on the gun line)");
    if (ok && F.shots.empty()) flags.push_back("no gunfire recorded in the window");
    out += "\"flags\":[";
    for (size_t i = 0; i < flags.size(); i++) out += std::string(i ? ",\n" : "\n") + jstr(flags[i]);
    out += "],\n";
    out += "\"unknown\":[\"fuel and ammunition remaining\",\"damage state of any aircraft (only hit events are recorded)\",\"kill confirmation (the recording has no kill event)\",\"pilot intent and radio calls\",\"gun-line aim error of each shot\"]\n}\n";
    F.json = out;
    F.flags = flags;
    return F;
}

}

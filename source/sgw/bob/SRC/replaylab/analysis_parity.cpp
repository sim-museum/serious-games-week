// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <cstdio>
#include <exception>

#include "acmi.h"
#include "analysis.h"
#include "identity.h"
#include "track.h"

using namespace replaylab;

static void num(double v) { if (std::isnan(v)) std::printf(" nan"); else std::printf(" %.17g", v); }

static void dump_comparison(const char* tag, const Comparison& c, const std::vector<std::string>& chans) {
    size_t n = c.axis.size();
    std::printf("CMP %s %zu", tag, n);
    if (n) { num(c.axis.front()); num(c.axis.back()); }
    std::printf("\n");
    if (!n) return;
    for (auto& k : chans) {
        if (!c.ref_vals.count(k)) continue;
        auto s = c.stats(k);
        std::printf("CS %s %s %zu", tag, k.c_str(), s.n);
        num(s.mean); num(s.rms); num(s.max_abs);
        std::printf("\n");
        for (int q = 0; q < 6; q++) {
            size_t i = q * (n - 1) / 5;
            std::printf("CV %s %s %zu", tag, k.c_str(), i);
            num(c.ref_vals.at(k)[i]); num(c.cmp_vals.at(k)[i]); num(c.diff.at(k)[i]);
            std::printf("\n");
        }
    }
    for (int q = 0; q < 6; q++) {
        size_t i = q * (n - 1) / 5;
        std::printf("CT %s %zu", tag, i);
        num(c.ref_t[i]); num(c.cmp_t[i]);
        if (!c.cross_track.empty()) { num(c.cross_track[i]); num(c.time_delta[i]); }
        std::printf("\n");
        double rt, ct;
        c.times_at(c.axis[i], &rt, &ct);
        std::printf("CA %s %zu", tag, i);
        num(rt); num(ct); num(c.axis_at_ref_time(c.ref_t[i])); num(c.interp(c.diff.at(chans.front()), c.axis[i] + 0.37));
        std::printf("\n");
    }
}

static void dump_td(const char* who, const Touchdown& t, bool ok) {
    std::printf("TD %s %d", who, ok ? 1 : 0);
    if (ok) { num(t.t); num(t.x); num(t.y); num(t.gs); num(t.sink); num(t.pitch); num(t.peak_g); num(t.ground_alt); num(t.rwy_dist); num(t.rwy_xtrack); num(t.extrapolated); }
    std::printf("\n");
}

int main(int argc, char** argv) {
    if (argc < 2) { std::fprintf(stderr, "usage: %s FILE.acmi [REFKEY [CMPKEY]]\n", argv[0]); return 2; }
    try {
        auto rec = read(argv[1]);
        auto air = rec->aircraft();
        auto ids = assign(air);
        std::map<std::string, std::pair<std::string, std::string>> names;
        for (RawObject* o : air) {
            std::string l = o->id;
            for (auto& ch : l) ch = (char)std::tolower((unsigned char)ch);
            names[l] = std::make_pair(ids[o->id].name, ids[o->id].colour);
        }
        for (auto& b : hit_bursts(rec->events, names, [&](double t) { return clock_text(*rec, t); })) {
            std::printf("BURST"); num(b.t0); num(b.t1); std::printf(" %d %s %s %s|%s\n", b.n, b.shooter.c_str(), b.target.c_str(), b.col.c_str(), b.text.c_str());
        }
        std::vector<RawObject*> usable;
        for (RawObject* o : air) if (o->t.size() > 50) usable.push_back(o);
        if (usable.size() < 2) { std::printf("NOPAIR\n"); return 0; }
        for (RawObject* o : usable) {
            Track tr(*o, nullptr);
            size_t bi = 0;
            for (size_t i = 0; i < tr.t.size(); i++) if (tr["g"][i] > tr["g"][bi]) bi = i;
            std::printf("GMAX %s %zu", o->id.c_str(), bi); num(tr.t[bi]); num(tr["g"][bi]); std::printf("\n");
        }
        RawObject *ro = usable[0], *co = nullptr;
        if (argc > 2) ro = rec->find(argv[2]);
        if (argc > 3) co = rec->find(argv[3]);
        if (!co) for (RawObject* o : usable) if (o != ro && ids[o->id].player) co = o;
        if (!co) for (RawObject* o : usable) if (o != ro) { co = o; break; }
        std::pair<double, double> origin(rec->ref_lon, rec->ref_lat);
        Track ref(*ro, &origin), cmp(*co, &origin);
        std::printf("PAIR %s|%s\n", ref.label.c_str(), cmp.label.c_str());
        std::vector<std::string> chans = {"alt", "gs", "vs", "g", "IAS", "roll", "pitch", "course", "fpa", "turn", "AOA", "AGL", "Throttle"};
        CompareArgs a;
        Comparison c;
        std::string err;
        for (const char* mode : {"time", "dist", "place"}) {
            a.mode = mode;
            if (!compare(ref, cmp, chans, a, &c, &err)) { std::printf("CMPERR %s %s\n", mode, err.c_str()); continue; }
            dump_comparison(mode, c, chans);
        }
        a.mode = "time"; a.have_point = true; a.point[0] = ref.ch["x"][ref.t.size() / 2]; a.point[1] = ref.ch["y"][ref.t.size() / 2]; a.point_alt = false;
        if (compare(ref, cmp, chans, a, &c, &err)) { std::printf("EV"); num(c.ref_event); num(c.cmp_event); std::printf("\n"); dump_comparison("timept", c, chans); }
        a.have_point = false; a.have_events = true; a.ref_event = ref.t[ref.t.size() / 3]; a.cmp_event = cmp.t[cmp.t.size() / 4];
        if (compare(ref, cmp, chans, a, &c, &err)) dump_comparison("timeev", c, chans);
        Runway rwy;
        if (!infer_runway(ref, &rwy, &err)) { std::printf("RWYERR %s\n", err.c_str()); return 0; }
        std::printf("RWY"); num(rwy.x); num(rwy.y); num(rwy.heading); num(rwy.elev); num(rwy.glide); std::printf(" %s|%s\n", rwy.source.c_str(), rwy.describe().c_str());
        runway_channels(ref, rwy);
        runway_channels(cmp, rwy);
        Touchdown tds[2];
        bool ok[2];
        const Track* trs[2] = {&ref, &cmp};
        for (int k = 0; k < 2; k++) {
            ok[k] = touchdown(*trs[k], &tds[k]);
            if (!ok[k]) ok[k] = touchdown(*trs[k], &tds[k], true, rwy.elev);
            if (ok[k]) runway_coords(rwy, tds[k].x, tds[k].y, &tds[k].rwy_dist, &tds[k].rwy_xtrack);
            dump_td(k ? "cmp" : "ref", tds[k], ok[k]);
        }
        for (int k = 0; k < 2; k++) {
            auto gv = gate_values(*trs[k]);
            for (int g = 0; g < 5; g++) {
                std::printf("GATE %s %d %d", k ? "cmp" : "ref", g, gv[g].ok ? 1 : 0);
                for (auto& kv : gv[g].v) { std::printf(" %s", kv.first.c_str()); num(kv.second); }
                std::printf("\n");
            }
        }
        std::vector<std::string> rch = {"hat", "gp_dev", "rwy_xtrack", "gs", "vs", "IAS", "pitch", "roll"};
        a = CompareArgs();
        a.mode = "runway";
        if (compare(ref, cmp, rch, a, &c, &err)) dump_comparison("runway", c, rch); else std::printf("CMPERR runway %s\n", err.c_str());
    } catch (const std::exception& e) {
        std::fprintf(stderr, "error: %s\n", e.what());
        return 1;
    }
    return 0;
}

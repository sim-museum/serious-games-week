// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <cmath>
#include <cstdio>
#include <map>
#include <memory>
#include <cstdlib>
#include <sstream>
#include <string>

#include "acmi.h"
#include "fight_facts.h"
#include "identity.h"
#include <functional>
#include <vector>

using namespace replaylab;

static int g_fail = 0, g_n = 0;
#define CHECK(c) do { g_n++; if (!(c)) { g_fail++; std::printf("FAIL %s:%d  %s\n", __FILE__, __LINE__, #c); } } while (0)

struct Pos { double x, y, z; };
typedef std::function<Pos(double)> PathFn;
struct GenAc { std::string id, name, color; double t0, t1; PathFn path; double removed = -1; };
struct GenShot { std::string shooter; double t0; int rounds; };
struct GenHit { double t; std::string target, shooter; };

static PathFn straight(double x0, double y0, double z0, double hdg_deg, double v, double vz = 0) {
    double h = hdg_deg * M_PI / 180.0;
    return [=](double t) { return Pos{x0 + v * std::sin(h) * t, y0 + v * std::cos(h) * t, z0 + vz * t}; };
}
static PathFn circle(double cx, double cy, double z, double r, double w_deg, double a0_deg) {
    return [=](double t) { double a = (a0_deg + w_deg * t) * M_PI / 180.0; return Pos{cx + r * std::sin(a), cy + r * std::cos(a), z}; };
}

static std::string gen_acmi(const std::vector<GenAc>& acs, const std::vector<GenShot>& shots, const std::vector<GenHit>& hits, double dur) {
    std::ostringstream o;
    o << "FileType=text/acmi/tacview\nFileVersion=2.2\n0,ReferenceTime=1940-09-15T00:00:00Z\n0,ReferenceLongitude=0\n0,ReferenceLatitude=0\n";
    std::vector<bool> seen(acs.size(), false), gone(acs.size(), false);
    std::vector<std::string> pend;
    int nextp = 10000;
    std::map<int, double> proj_end;
    for (double t = 0; t <= dur + 1e-9; t += 0.5) {
        char hdr[32]; std::snprintf(hdr, sizeof hdr, "#%.2f\n", t); o << hdr;
        for (size_t i = 0; i < acs.size(); i++) {
            const GenAc& a = acs[i];
            if (t < a.t0 - 1e-9 || t > a.t1 + 1e-9 || gone[i]) continue;
            if (a.removed >= 0 && t >= a.removed) { o << "-" << a.id << "\n"; gone[i] = true; continue; }
            Pos p = a.path(t), q = a.path(t + 0.1);
            double hd = std::atan2(q.x - p.x, q.y - p.y) * 180.0 / M_PI; if (hd < 0) hd += 360;
            char buf[256];
            std::snprintf(buf, sizeof buf, "%s,T=0|0|%.2f|0|0|%.2f|%.2f|%.2f|%.2f", a.id.c_str(), p.z, hd, p.x, p.y, hd);
            o << buf;
            if (!seen[i]) { o << ",Name=" << a.name << ",Type=Air+FixedWing,Color=" << a.color; seen[i] = true; }
            o << "\n";
        }
        for (const GenShot& s : shots) {
            for (int r = 0; r < s.rounds; r++) {
                double tr = s.t0 + 0.1 * r;
                if (std::fabs(tr - t) > 0.25 - 1e-9 || tr < t - 0.25 + 1e-9) continue;
                if (tr < t - 0.25 + 1e-9) continue;
                for (const GenAc& a : acs) if (a.id == s.shooter) {
                    Pos p = a.path(t);
                    char buf[256];
                    std::snprintf(buf, sizeof buf, "%d,T=0|0|%.2f|%.2f|%.2f,Type=Projectile+Bullet,Name=MG,Parent=%s,Color=Yellow\n", nextp, p.z, p.x, p.y, s.shooter.c_str());
                    o << buf;
                    proj_end[nextp] = t + 0.5;
                    nextp++;
                }
            }
        }
        for (auto it = proj_end.begin(); it != proj_end.end();) {
            if (it->second <= t + 1e-9 && it->second > t - 0.25) { o << "-" << it->first << "\n"; it = proj_end.erase(it); } else ++it;
        }
        for (const GenHit& h : hits) if (std::fabs(h.t - t) < 0.25 && h.t >= t - 0.25 + 1e-9) o << "0,Event=Message|" << h.target << "|hit by " << h.shooter << "\n";
    }
    return o.str();
}
static std::unique_ptr<Recording> rec_of(const std::string& text) { return read_text(text, "synthetic.acmi"); }
static bool has(const std::string& hay, const std::string& needle) { return hay.find(needle) != std::string::npos; }
static int count(const std::string& hay, const std::string& needle) { int n = 0; for (size_t p = hay.find(needle); p != std::string::npos; p = hay.find(needle, p + 1)) n++; return n; }
static double num_after(const std::string& hay, const std::string& key) { size_t p = hay.find(key); return p == std::string::npos ? -1e18 : std::atof(hay.c_str() + p + key.size()); }
static const FactsPhase* phase_of(const Facts& f, const std::string& kind, size_t nth = 0) {
    for (auto& p : f.phases) if (p.kind == kind && nth-- == 0) return &p;
    return nullptr;
}

static void test_identity() {
    RawObject sp("1"), bf("2"), he("3"), mg("4"), ju("5");
    sp.props["Name"] = "Spitfire"; sp.props["Color"] = "Blue";
    bf.props["Name"] = "Bf-109"; bf.props["Color"] = "Blue";
    he.props["Name"] = "He-111"; he.props["Color"] = "Red";
    mg.props["Name"] = "MiG-15"; mg.props["Color"] = "Red";
    ju.props["Name"] = "Ju 87";
    CHECK(aircraft_type("Spitfire").nation == "RAF" && aircraft_type("Spitfire").role == "fighter");
    CHECK(aircraft_type("Hurricane").key == "hurricane");
    CHECK(aircraft_type("Bf-109").display == "Bf 109");
    CHECK(aircraft_type("bf110").nation == "Luftwaffe");
    CHECK(aircraft_type("He-111").role == "bomber" && aircraft_type("Do-17").role == "bomber");
    CHECK(aircraft_type("Ju-88").key == "ju88" && aircraft_type("Ju-87").key == "ju87");
    CHECK(aircraft_type("F-86").key == "sabre" && aircraft_type("MiG-15").key == "mig");
    CHECK(aircraft_type("Zeppelin").key.empty());
    CHECK(combat_side_of(sp) == "RAF");
    CHECK(combat_side_of(bf) == "Luftwaffe");
    CHECK(combat_side_of(he) == "Luftwaffe");
    CHECK(combat_side_of(mg) == "Red");
    CHECK(combat_side_of(ju) == "Luftwaffe");
    CHECK(kind_of("Bf-109").empty() && kind_of("F-86") == "sabre" && kind_of("MiG-15") == "mig");
}

static void test_shots_and_outcomes() {
    std::vector<GenAc> acs = {
        {"a1", "Spitfire", "Blue", 0, 40, straight(0, 0, 3000, 90, 120)},
        {"b1", "Bf-109", "Red", 0, 40, straight(200, 0, 3000, 90, 120), 30.0},
        {"c1", "Hurricane", "Blue", 0, 40, straight(0, 5000, 3000, 90, 120)},
    };
    std::vector<GenShot> shots = {{"a1", 10.0, 8}};
    std::vector<GenHit> hits = {{10.5, "b1", "a1"}, {10.7, "b1", "a1"}, {10.9, "b1", "a1"}};
    std::string txt = gen_acmi(acs, shots, hits, 40);
    auto rec = rec_of(txt);
    Facts f = compute_facts(*rec);
    CHECK(has(f.json, "\"schema\":1"));
    CHECK(has(f.json, "\"game\":\"bob\""));
    CHECK(has(f.json, "\"side\":\"RAF\"") && has(f.json, "\"side\":\"Luftwaffe\""));
    CHECK(f.shots.size() == 1);
    if (f.shots.size() == 1) {
        const FactsShot& s = f.shots[0];
        CHECK(s.shooter == "a1" && s.target == "b1" && s.hits == 3);
        CHECK(has(s.fields_json, "\"rounds_fired\":8"));
        CHECK(has(s.fields_json, "\"range_m\":200"));
        CHECK(has(s.fields_json, "\"angle_off_deg\":0.0"));
        CHECK(has(s.fields_json, "\"deflection_deg\":0.0"));
        CHECK(has(s.fields_json, "\"target_source\":\"hit_event\""));
        CHECK(has(s.fields_json, "\"result\":\"hit\""));
    }
    CHECK(has(f.json, "\"event\":\"damage\",\"object\":\"b1\",\"by\":\"a1\",\"detail\":\"hits 3\""));
    CHECK(has(f.json, "\"event\":\"removed\"") || has(f.json, "\"event\":\"removed_after_hits\""));
    CHECK(has(f.json, "\"event\":\"removed\",\"object\":\"b1\",\"cause\":\"UNKNOWN\""));
    CHECK(has(f.json, "\"fuel_pct_end\":\"UNKNOWN\""));
    Facts g = compute_facts(*rec_of(txt));
    CHECK(f.json == g.json);
    acs[1].removed = 12.0;
    Facts h = compute_facts(*rec_of(gen_acmi(acs, shots, hits, 40)));
    CHECK(has(h.json, "\"event\":\"removed_after_hits\",\"object\":\"b1\",\"by\":\"a1\",\"confidence\":\"low\""));
    std::vector<GenAc> far = {{"a1", "Spitfire", "Blue", 0, 20, straight(0, 0, 3000, 90, 120)}, {"b1", "Bf-109", "Red", 0, 20, straight(0, 6000, 3000, 90, 120)}};
    Facts u = compute_facts(*rec_of(gen_acmi(far, {{"a1", 5.0, 4}}, {}, 20)));
    CHECK(u.shots.size() == 1 && u.shots[0].target == "UNKNOWN" && has(u.shots[0].fields_json, "\"range_m\":\"UNKNOWN\""));
    FactsOptions w; w.from_s = 5; w.to_s = 20;
    Facts ww = compute_facts(*rec, w);
    CHECK(has(ww.json, "\"from_s\":5.0") && has(ww.json, "\"to_s\":20.0"));
}

#include "fight_facts_test_det.inc"

int main() {
    test_identity();
    test_shots_and_outcomes();
    test_merge_and_energy();
    test_turn_fight();
    test_formations();
    test_intercept_and_escort();
    test_unknowns();
    test_selfhit_and_flyby();
    std::printf("fight_facts_test: %d checks, %d failed\n", g_n, g_fail);
    return g_fail ? 1 : 0;
}

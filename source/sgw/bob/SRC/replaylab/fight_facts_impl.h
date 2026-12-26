// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#include <cmath>
#include <map>
#include <memory>
#include <string>
#include <utility>
#include <vector>

#include "acmi.h"
#include "fight_facts.h"
#include "identity.h"
#include "track.h"

namespace replaylab {
namespace ff {

constexpr double DT = 1.0;
constexpr double RAD = 3.14159265358979323846 / 180.0;
constexpr double DEG = 180.0 / 3.14159265358979323846;

std::string jstr(const std::string& s);
std::string jnum(double v, int dec);
struct Obj {
    std::vector<std::pair<std::string, std::string>> kv;
    Obj& raw(const std::string& k, const std::string& v) { kv.push_back({k, v}); return *this; }
    Obj& s(const std::string& k, const std::string& v) { return raw(k, jstr(v)); }
    Obj& n(const std::string& k, double v, int dec = 1) { return raw(k, jnum(v, dec)); }
    Obj& i(const std::string& k, long v) { return raw(k, std::to_string(v)); }
    Obj& b(const std::string& k, bool v) { return raw(k, v ? "true" : "false"); }
    std::string body() const;
    std::string str() const { return "{" + body() + "}"; }
};
std::string jarr_s(const std::vector<std::string>& v);

struct AC {
    RawObject* raw = nullptr;
    std::string id, call;
    AircraftType ty;
    std::string side;
    bool player = false;
    std::unique_ptr<Track> tr;
    std::vector<double> x, y, z, vx, vy, vz, spd, turn, es, ias;
    double first_t = NaN, last_t = NaN;
    bool fighter() const { return ty.role != "bomber"; }
    bool bomber() const { return ty.role == "bomber"; }
    bool at(size_t k) const { return k < x.size() && std::isfinite(x[k]) && std::isfinite(z[k]); }
};

struct Scene {
    const Recording* rec = nullptr;
    double t_start = 0, t_end = 0;
    size_t K = 0;
    int skipped = 0;
    std::vector<std::unique_ptr<AC>> ac;
    double time(size_t k) const { return t_start + (double)k * DT; }
    long index(double t) const;
    AC* find(const std::string& id) const;
};

bool id_less(const std::string& a, const std::string& b);
std::vector<std::string> sorted_ids(std::vector<std::string> v);

double range3(const AC& a, const AC& b, size_t k);
double range2(const AC& a, const AC& b, size_t k);
double ata_deg(const AC& a, const AC& b, size_t k);
double heading_diff_deg(const AC& a, const AC& b, size_t k);
double tail_angle_off_deg(const AC& shooter, const AC& target, size_t k);
double deflection_deg(const AC& shooter, const AC& target, size_t k);
bool opposed(const AC& a, const AC& b);

struct Hit { double t; std::string target, shooter; };
std::vector<Hit> parse_hits(const Recording& rec);

struct Eng { std::string id; double t0 = 0, t1 = 0; std::vector<std::string> members; std::string fields_json; };

struct Ctx {
    const Scene* sc = nullptr;
    const Recording* rec = nullptr;
    const std::vector<Hit>* hits = nullptr;
    std::vector<FactsPhase> phases;
    std::vector<Eng> engagements;
    std::vector<std::string> formations_json;
    std::map<std::string, std::pair<std::string, std::string>> flight_role;
    std::vector<std::string> flags;
};
void detect_phases(Ctx& cx);

}
}

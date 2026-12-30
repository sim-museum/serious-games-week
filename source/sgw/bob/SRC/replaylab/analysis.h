// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#include <functional>
#include <map>
#include <set>
#include <string>
#include <utility>
#include <vector>

#include "acmi.h"
#include "track.h"

namespace replaylab {

struct Burst {
    double t0 = 0, t1 = 0;
    int n = 1;
    std::string shooter, target;
    std::string col, text;
    std::string tcol;
    bool to_player = false;
};
class HitIndex {
public:
    void feed(const std::vector<Event>& events);
    const std::vector<Burst>& raw() const { return out_; }
    void reset() { *this = HitIndex(); }
private:
    void add(const Event& e);
    size_t seen_ = 0;
    double last_t_ = -1e300;
    std::map<std::pair<std::string, std::string>, size_t> cur_;
    std::vector<Burst> out_;
};
void finalize_bursts(std::vector<Burst>& bursts, const std::map<std::string, std::pair<std::string, std::string>>& names,
                     const std::function<std::string(double)>& clock_text, const std::set<std::string>* players = nullptr);
std::vector<Burst> hit_bursts(const std::vector<Event>& events, const std::map<std::string, std::pair<std::string, std::string>>& names,
                              const std::function<std::string(double)>& clock_text, double gap = 1.5);

std::string clock_text(const Recording& rec, double t);

constexpr double NM = 1852.0;
extern const double GATES_NM[5];

struct Runway {
    double x = 0, y = 0, heading = 0, elev = 0, glide = 3.0;
    std::string source = "given";
    std::string describe() const;
};
void runway_coords(const Runway& r, double x, double y, double* dist, double* xtrack);
void runway_channels(Track& tr, const Runway& r);

struct Touchdown {
    double t = NaN, x = NaN, y = NaN, gs = NaN, sink = NaN, pitch = NaN, peak_g = NaN, ground_alt = NaN;
    double rwy_dist = NaN, rwy_xtrack = NaN, extrapolated = 0.0;
};
bool ground_reference(const Track& tr, double* out, double settle_s = 2.0);
bool touchdown(const Track& tr, Touchdown* out, bool have_ground = false, double ground_alt = 0, double tol = 0.3, double flare_from = 15.0);
bool infer_runway(const Track& tr, Runway* out, std::string* err, double glide = 3.0, double min_roll_s = 3.0);
std::vector<char> final_approach(const Track& tr);
struct Gate { bool ok = false; std::map<std::string, double> v; };
std::vector<Gate> gate_values(const Track& tr);

struct Comparison {
    const Track *ref = nullptr, *cmp = nullptr;
    std::string mode, axis_label;
    Array axis;
    std::map<std::string, Array> ref_vals, cmp_vals, diff;
    Array ref_t, cmp_t, cross_track, time_delta;
    double ref_event = NaN, cmp_event = NaN;
    bool has_runway = false;
    Runway runway;
    void times_at(double a, double* rt, double* ct) const;
    double axis_at_ref_time(double t) const;
    struct Stats { size_t n = 0; double mean = NaN, rms = NaN, max_abs = NaN; };
    Stats stats(const std::string& name) const;
    double interp(const Array& vals, double a) const;
};
double closest_approach(const Track& tr, double x, double y, const double* alt, size_t* idx = nullptr);
struct CompareArgs {
    std::string mode = "time";
    bool have_events = false;
    double ref_event = NaN, cmp_event = NaN;
    bool have_point = false;
    double point[3] = {0, 0, 0};
    bool point_alt = false;
    double step = 0;
};
bool compare(const Track& ref, const Track& cmp, const std::vector<std::string>& channels, const CompareArgs& a, Comparison* out, std::string* err);

}

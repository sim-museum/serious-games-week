// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#include <map>
#include <string>
#include <utility>
#include <vector>

#include "acmi.h"

namespace replaylab {

constexpr double G0 = 9.80665;
constexpr double JUMP_MS = 1500.0;
constexpr double EARTH_R = 6371008.8;

typedef std::vector<double> Array;

double np_interp(double x, const Array& xp, const Array& fp, double left, double right);
Array np_interp(const Array& x, const Array& xp, const Array& fp);
Array smooth(const Array& a, const Array& t, double window_s);
Array unwrap_deg(const Array& a);
Array np_gradient(const Array& f, const Array& x);
double py_mod(double a, double b);

struct Track {
    const RawObject* raw = nullptr;
    std::string label, source, frame;
    Array t;
    std::map<std::string, Array> ch;
    std::vector<std::pair<size_t, size_t>> segments;

    Track(const RawObject& raw, const std::pair<double, double>* origin = nullptr, double smooth_s = 0.5,
          const std::string& label = "", const std::string& source = "");

    bool has(const std::string& name) const { return ch.count(name) != 0; }
    const Array& operator[](const std::string& name) const { return ch.at(name); }
    std::vector<std::string> channels() const;
    double at(const std::string& name, double t) const;
    Array at(const std::string& name, const Array& t) const;
    double duration() const { return t.empty() ? 0.0 : t.back() - t.front(); }
    Array path_breaks(const Array& a) const;
private:
    std::vector<std::pair<size_t, size_t>> find_segments() const;
    std::map<std::string, Array> derive(size_t a, size_t b, double smooth_s) const;
};

bool at_clock(const Track& tr, double t);

struct Attitude { double yaw, pitch, roll; };
Attitude attitude_at(const Track& tr, double t);
Attitude attitude_idx(const Track& tr, size_t idx);

struct Vec3 { double x, y, z; };
void body_axes(double yaw, double pitch, double roll, Vec3* fwd, Vec3* right, Vec3* up);

}

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#include <cmath>
#include <limits>
#include <map>
#include <memory>
#include <string>
#include <unordered_map>
#include <utility>
#include <vector>

namespace replaylab {

constexpr double NaN = std::numeric_limits<double>::quiet_NaN();

enum Pose { LON = 0, LAT, ALT, ROLL, PITCH, YAW, U, V, HEADING, NPOSE };
extern const char* const POSE_NAMES[NPOSE];

struct RawObject {
    std::string id;
    std::map<std::string, std::string> props;
    std::vector<double> t;
    std::vector<double> pose[NPOSE];
    std::map<std::string, std::vector<double>> channels;
    bool has_removed = false;
    double removed_at = NaN;
    double state[NPOSE];
    std::map<std::string, double> num;

    explicit RawObject(const std::string& oid);
    std::string prop(const std::string& k) const;
    bool has_prop(const std::string& k) const { return props.count(k) != 0; }
    std::string name() const;
    std::string label() const;
};

struct Event { double t; std::string text; };

struct Recording {
    std::map<std::string, std::string> globals;
    std::vector<std::unique_ptr<RawObject>> objects;
    std::unordered_map<std::string, RawObject*> by_id;
    std::vector<Event> events;
    double ref_lon = 0.0, ref_lat = 0.0;
    std::string source;

    RawObject* get(const std::string& id) const;
    std::vector<RawObject*> aircraft() const;
    std::vector<RawObject*> projectiles() const;
    RawObject* find(const std::string& key) const;
    struct ObjEvent { double t; std::string type, text; };
    std::vector<ObjEvent> object_events(const std::string& oid) const;
};

double parse_num(const std::string& s, bool* ok);
std::vector<std::string> split_props(const std::string& s);

std::unique_ptr<Recording> read_text(const std::string& text, const std::string& source = "");
std::unique_ptr<Recording> read(const std::string& path);

class LiveReader {
public:
    explicit LiveReader(const std::string& path) : path_(path), rec_(new Recording) { rec_->source = path; }
    bool poll();
    void finish();
    const Recording& rec() const { return *rec_; }
    double newest() const { return t_; }
    unsigned long long size_seen() const { return off_; }
    int restarts = 0;
private:
    void feed(const std::string& chunk);
    std::string path_, held_;
    std::unique_ptr<Recording> rec_;
    unsigned long long off_ = 0;
    double t_ = 0.0;
    bool first_ = true;
};

}

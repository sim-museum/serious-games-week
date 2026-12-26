// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#include <string>
#include <vector>

#include "analysis.h"
#include "scene.h"

namespace replaylab {

class AnalysisPanel {
public:
    enum Mode { OFF = 0, PLOTS, CMP_TIME, CMP_DIST, CMP_PLACE, CMP_RUNWAY, LANDING, NMODES };
    static constexpr int NGROUPS = 4;

    void attach(Scene* sc);
    void refresh_data(bool with_bursts = true);
    Mode mode = OFF;
    int group = 0;
    void cycle_mode() { mode = (Mode)((mode + 1) % NMODES); }
    void cycle_group() { group = (group + 1) % NGROUPS; }
    bool active() const { return mode != OFF; }
    std::string mode_label() const;
    std::string group_label() const;

    Frame frame(int w, int h);
    bool seek_time(double x, int w, double* t) const;

    const std::vector<Burst>& bursts() const { return bursts_; }

private:
    struct Row {
        std::string name;
        struct S { const Array* x; Array y; std::string col, label; };
        std::vector<S> series;
        std::string unit;
    };
    Scene* sc_ = nullptr;
    std::vector<Burst> bursts_;
    Comparison cmp_;
    bool cmp_ok_ = false;
    std::string cmp_msg_;
    int key_mode_ = -1, key_ref_ = -2, key_cmp_ = -2, key_group_ = -1;
    Runway runway_;
    bool have_runway_ = false;
    std::vector<std::string> cmp_chans_;
    double x0_ = 0, x1_ = 1;

    void ensure_compare();
    void landing_lines(std::vector<std::pair<std::string, std::string>>& lines);
    std::vector<std::string> channels() const;
};

}

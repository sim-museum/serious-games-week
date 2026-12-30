// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#include <string>
#include <vector>

#include "acmi.h"

namespace replaylab {

struct FactsOptions {
    double from_s = -1e18, to_s = 1e18;
    std::string file_label;
};

struct FactsPhase {
    std::string id, kind;
    double t0 = 0, t1 = 0;
    std::vector<std::string> between;
    std::string confidence = "high";
    std::string fields_json;
};

struct FactsShot { double t0 = 0, t1 = 0; std::string shooter, target; int hits = 0; std::string fields_json; };

struct Facts {
    std::string json;
    std::vector<FactsPhase> phases;
    std::vector<FactsShot> shots;
    std::vector<std::string> flags;
};

Facts compute_facts(const Recording& rec, const FactsOptions& opt = FactsOptions());
inline std::string fight_facts_json(const Recording& rec, const FactsOptions& opt = FactsOptions()) { return compute_facts(rec, opt).json; }

}

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "acmi.h"

namespace replaylab {

extern const char* const MA_HMAP_DEFAULT;
extern const char* const BOB_HMAP_DEFAULT;
extern const char* const FF_HMAP_DEFAULT;

struct HeightGrid {
    std::vector<uint16_t> h;
    int nx = 0, nz = 0;
    double u0 = 0, v0 = 0, cell = 1;
    bool has_unknown = true;
    uint16_t unknown = 0xFFFF;

    double height_at(double u, double v) const;
    void colour(double h, double rgb[3]) const;
};

std::unique_ptr<HeightGrid> load_mahm(const std::string& path);
std::unique_ptr<HeightGrid> provider_for(const std::map<std::string, std::string>& globals, const std::string& path = "");

}

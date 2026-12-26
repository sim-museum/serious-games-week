// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "geom.h"
#include "terrain.h"

namespace replaylab {

struct Geom {
    std::vector<float> pos, col;
    std::vector<uint32_t> idx;
    size_t nverts() const { return pos.size() / 3; }
};

struct Model {
    std::vector<V3> v;
    std::vector<std::array<int, 3>> f;
    std::vector<double> sh;
};
const Model* model_for(const std::string& kind);

struct Shape {
    std::vector<V3> v;
    std::vector<std::array<int, 3>> f;
    std::vector<std::array<float, 3>> col;
    double span = 0, halfspan = 0;
};
std::string shape_key(const std::string& acmi_name);
const Shape* shape_for(const std::string& acmi_name);

std::shared_ptr<Geom> terrain_mesh(const HeightGrid& g, const double box[4], double margin, int max_side,
                                   double vscale, const double origin[2], double floor_m);
std::shared_ptr<Geom> make_sky();
std::shared_ptr<Geom> make_ground();
constexpr double SKY_R = 700000.0;

}

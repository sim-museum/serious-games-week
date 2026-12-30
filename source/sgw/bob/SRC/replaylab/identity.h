// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#include <map>
#include <string>
#include <vector>

#include "acmi.h"

namespace replaylab {

extern const char* const RED_SHADES[8];
extern const char* const BLUE_SHADES[8];
extern const char* const NEUTRAL[8];

struct Identity {
    std::string id, name, side, role, group, colour, display;
    int flight = 0, element = 0;
    bool player = false;
    std::string nation, type, unit, place;
    int section = 0, slot = 0;
};

std::string lighten(const std::string& hexcol, double f = 0.25);
std::string kind_of(const std::string& name);
std::string side_of(const RawObject& o);
struct AircraftType {
    std::string key;
    std::string display;
    std::string nation;
    std::string role;
};
AircraftType aircraft_type(const std::string& name);
std::string combat_side_of(const RawObject& o);

std::string bob_place(const std::string& nation, const std::string& role, int section, int slot, int slots_in_section);

std::map<std::string, Identity> assign(const std::vector<RawObject*>& objs);

}

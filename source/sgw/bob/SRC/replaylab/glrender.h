// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#include "scene.h"

namespace replaylab {

void gl_render(const Frame& f, int vx = 0, int vy = 0);
void gl_font_reset();

}

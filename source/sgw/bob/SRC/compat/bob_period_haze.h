// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_PERIOD_HAZE_H
#define BOB_PERIOD_HAZE_H

unsigned long bob_hz_render_state(int st, unsigned long v);

void bob_hz_view_height(double ycm);

int bob_hz_raw_fog(float rgb[3], float* start, float* end);

#endif

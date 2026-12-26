// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_WEATHER_H
#define BOB_WEATHER_H

enum { BOB_WX_CLEAR = 0, BOB_WX_FAIR, BOB_WX_BROKEN, BOB_WX_HAZY, BOB_WX_HIGH, BOB_WX_OVERCAST, BOB_WX_RAIN, BOB_WX_KINDS };

int         bob_wx_on(void);
int         bob_wx_classify(double vis_cm, const long base_cm[3], const long top_cm[3], const int cover[3], float* keep, float* vis_m);
const char* bob_wx_name(int kind);
int         bob_wx_cumulus_keep(long x, long z, float keep);
float       bob_wx_cumulus_base_m(const long base_cm[3], const long top_cm[3], const int cover[3]);

void        bob_wx_frame(int kind, float vis_m, float low_base_m, float low_top_m);
int         bob_wx_frame_kind(void);
float       bob_wx_frame_vis(void);
void        bob_wx_frame_low(float* base_m, float* top_m);

#endif

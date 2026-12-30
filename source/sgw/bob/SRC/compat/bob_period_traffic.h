// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_PERIOD_TRAFFIC_H
#define BOB_PERIOD_TRAFFIC_H
void bob_period_traffic_arm(int routesOption, long timeOfDayCs);
#ifdef __cplusplus
extern "C" {
#endif
void bob_period_traffic_endscene(int usew, float zfactor, float m33, float m43);
#ifdef __cplusplus
}
#endif
#endif

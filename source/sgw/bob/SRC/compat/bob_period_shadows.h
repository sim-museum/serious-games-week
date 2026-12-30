// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_PERIOD_SHADOWS_H
#define BOB_PERIOD_SHADOWS_H
#ifdef __cplusplus
extern "C" {
#endif
void bob_period_shadows_arm(void);
void bob_period_shadows_endscene(int usew, float zfactor, const float* p16);
int  bob_scenery_block_trees(int xb, int zb, const float** rec);
#ifdef __cplusplus
}
#endif
#endif

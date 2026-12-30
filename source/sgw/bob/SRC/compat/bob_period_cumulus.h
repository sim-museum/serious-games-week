// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_PERIOD_CUMULUS_H
#define BOB_PERIOD_CUMULUS_H
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
enum { BOB_PCU_MAX = 36 };
int bob_pcu_on(void);
int bob_pcu_set_on(int on);
int32_t bob_pcu_base_for(float wx_base_m);
int bob_pcu_field(int32_t cx, int32_t cz, const unsigned char* randtable, const int32_t* halfh, int32_t base_cm,
                  int32_t* x, int32_t* y, int32_t* z, int32_t* slot);
#ifdef __cplusplus
}
#endif
#endif

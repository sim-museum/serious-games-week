// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_PERIOD_BOMBSMOKE_H
#define BOB_PERIOD_BOMBSMOKE_H
#ifdef __cplusplus
extern "C" {
#endif
void bob_bombsmoke_event(long x, long y, long z, int size);
int  bob_bombsmoke_count(void);
int  bob_bombsmoke_get(int i, double* u, double* y, double* v, int* size, double* age);
void bob_bombsmoke_draw(void (*emit)(void*, double, double, double, float, float), void* ctx, double ex, double ez,
                        double scroll, double day, const float* fc, double windX, double windZ);
#ifdef __cplusplus
}
#endif
#endif

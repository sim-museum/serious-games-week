// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_LANDMARKS_H
#define BOB_LANDMARKS_H
#ifdef __cplusplus
extern "C" {
#endif
struct BobScnState;
int  bob_landmarks_collect(const struct BobScnState* st);
void bob_landmarks_draw(int nocull);
#ifdef __cplusplus
}
#endif
#endif

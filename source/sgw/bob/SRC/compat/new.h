// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma pack(push)
#pragma pack()
#ifndef FF_COMPAT_NEW_H
#define FF_COMPAT_NEW_H
#ifdef __cplusplus
#include <new>
#include <cstddef>
typedef void (*_PNH)(void);
static inline _PNH _set_new_handler(_PNH h) { (void)h; return (_PNH)0; }
#if defined(__cplusplus) && defined(__clang__)
template <class F> static inline F _set_new_handler(F h) { (void)h; return (F)0; }
#endif
#endif
#endif

#pragma pack(pop)

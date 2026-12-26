// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma pack(push)
#pragma pack()
#ifndef FF_COMPAT_STDIO_COMPAT_H
#define FF_COMPAT_STDIO_COMPAT_H
#ifdef FF_LINUX
#include <stdio.h>
#ifdef __cplusplus
extern "C" {
#endif
FILE *fopen_nocase(const char *filepath, const char *mode);
int   open_nocase(const char *filepath, int flags, int mode);
#ifdef __cplusplus
}
#endif
#endif
#endif

#pragma pack(pop)

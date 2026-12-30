// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#if defined(_WIN32)
#include_next <direct.h>
#else
#pragma pack(push)
#pragma pack()
#ifndef FF_COMPAT_DIRECT_H
#define FF_COMPAT_DIRECT_H
#ifdef FF_LINUX
#pragma pack(push,8)
#include <unistd.h>
#include <sys/stat.h>
#pragma pack(pop)
#define _getcwd getcwd
#define _chdir  chdir
#define _rmdir  rmdir
static inline int _mkdir(const char *path) { return mkdir(path, 0755); }
static inline int _chdrive(int drive) { (void)drive; return 0; }
static inline int _getdrive(void) { return 3;  }
#endif
#endif

#pragma pack(pop)
#endif

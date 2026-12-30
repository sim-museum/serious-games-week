// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma pack(push)
#pragma pack()
#ifndef FF_COMPAT_MBSTRING_H
#define FF_COMPAT_MBSTRING_H
#ifdef FF_LINUX
#include <string.h>
#include <strings.h>
#define _mbscmp(a, b)  strcmp((const char *)(a), (const char *)(b))
#define _mbsicmp(a, b) strcasecmp((const char *)(a), (const char *)(b))
#define _mbscpy(a, b)  strcpy((char *)(a), (const char *)(b))
#define _mbslen(a)     strlen((const char *)(a))
#define _mbschr(a, c)  strchr((const char *)(a), (c))
#define _mbsrchr(a, c) strrchr((const char *)(a), (c))
#define _mbsstr(a, b)  strstr((const char *)(a), (const char *)(b))
#endif
#endif

#pragma pack(pop)

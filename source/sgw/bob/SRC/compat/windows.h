// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma pack(push)
#pragma pack()
#ifndef FF_COMPAT_WINDOWS_H
#define FF_COMPAT_WINDOWS_H

#ifdef FF_LINUX

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>
#include <unistd.h>
#include <sys/types.h>

#define _INC_WINDOWS
#define _WINDOWS_
#define __WINDOWS_H

#include "compat_types.h"
#include "compat_winbase.h"
#include "compat_wingdi.h"
#include "compat_winuser.h"

static inline LONG GetMessageTime(void) { return (LONG)GetTickCount(); }
#define GetCurrentTime() GetTickCount()

#ifndef WINVER
#define WINVER 0x0500
#endif
#ifndef _WIN32_WINNT
#define _WIN32_WINNT 0x0500
#endif

#include "bob_dx_extra.h"

#endif
#endif

#pragma pack(pop)

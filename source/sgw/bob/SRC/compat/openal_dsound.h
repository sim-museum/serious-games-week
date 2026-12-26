// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma pack(push)
#pragma pack()

#ifndef FF_COMPAT_OPENAL_DSOUND_H
#define FF_COMPAT_OPENAL_DSOUND_H

#ifdef FF_LINUX

#include "compat_types.h"
#include "objbase.h"
#include "dsound.h"

struct OpenALDirectSound;
struct OpenALSoundBuffer;
struct OpenAL3DBuffer;
struct OpenAL3DListener;
struct OpenALSoundNotify;

extern "C" void FF_OpenALShutdown(void);

#endif
#endif

#pragma pack(pop)

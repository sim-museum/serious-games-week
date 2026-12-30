// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma pack(push)
#pragma pack()
#ifndef FF_COMPAT_MMREG_H
#define FF_COMPAT_MMREG_H
#ifdef FF_LINUX
#include "mmsystem.h"
#define WAVE_FORMAT_ADPCM      2
#define WAVE_FORMAT_IEEE_FLOAT 3
#define WAVE_FORMAT_IMA_ADPCM  0x0011
#endif
#endif

#pragma pack(pop)

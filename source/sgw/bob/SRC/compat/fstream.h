// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma pack(push)
#pragma pack()
#ifndef BOB_COMPAT_FSTREAM_H
#define BOB_COMPAT_FSTREAM_H
#pragma pack(push,8)
#include <fstream>
#pragma pack(pop)
#include "iostream.h"
using std::filebuf;
using std::ifstream;
using std::ofstream;
using std::fstream;
#endif

#pragma pack(pop)

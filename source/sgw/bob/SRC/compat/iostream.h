// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma pack(push)
#pragma pack()
#ifndef BOB_COMPAT_IOSTREAM_H
#define BOB_COMPAT_IOSTREAM_H
#pragma pack(push,8)
#include <iostream>
#include <iomanip>
#pragma pack(pop)
using std::ios;
using std::ios_base;
using std::istream;
using std::ostream;
using std::iostream;
using std::streambuf;
using std::streampos;
using std::streamoff;
using std::streamsize;
using std::cin;
using std::cout;
using std::cerr;
using std::clog;
using std::endl;
using std::ends;
using std::flush;
using std::ws;
using std::dec;
using std::hex;
using std::oct;
using std::setw;
using std::setfill;
using std::setprecision;
using std::setbase;
using std::setiosflags;
using std::resetiosflags;
#endif

#pragma pack(pop)

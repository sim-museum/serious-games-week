// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma pack(push)
#pragma pack()
#ifndef FF_COMPAT_CONIO_H
#define FF_COMPAT_CONIO_H
#ifdef FF_LINUX
#include <stdio.h>
static inline int _kbhit(void) { return 0; }
static inline int _getch(void) { return getchar(); }
static inline int _putch(int c) { return putchar(c); }
#define kbhit _kbhit
#define getch _getch
static inline int _outp(unsigned short port, int v) { (void)port; (void)v; return v; }
static inline unsigned short _outpw(unsigned short port, unsigned short v) { (void)port; (void)v; return v; }
static inline int _inp(unsigned short port) { (void)port; return 0; }
#define outp  _outp
#define outpw _outpw
#define inp   _inp
#endif
#endif

#pragma pack(pop)

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef PORT_MAC_LINUX_INPUT_H
#define PORT_MAC_LINUX_INPUT_H
// macOS has no <linux/input.h>. Joysticks come from SDL there (as on Windows); these names only let the shared code compile.
struct input_event { struct { long tv_sec, tv_usec; } time; unsigned short type, code; int value; };
struct input_absinfo { int value, minimum, maximum, fuzz, flat, resolution; };
#define EV_SYN 0x00
#define EV_KEY 0x01
#define EV_ABS 0x03
#define SYN_REPORT 0
#define SYN_DROPPED 3
#define KEY_CNT 0x300
#define ABS_CNT 0x40
#define EVIOCGNAME(len) (0x1000 + (len))
#define EVIOCGBIT(ev, len) (0x2000 + (ev) * 0x100 + (len))
#define EVIOCGKEY(len) (0x3000 + (len))
#define EVIOCGABS(abs) (0x4000 + (abs))
#endif

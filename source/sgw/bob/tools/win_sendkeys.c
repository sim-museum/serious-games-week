// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>

static void sendkey(WORD vk, int up)
{
    INPUT in; ZeroMemory(&in, sizeof in);
    in.type = INPUT_KEYBOARD;
    in.ki.wVk = vk;
    in.ki.wScan = (WORD)MapVirtualKeyA(vk, MAPVK_VK_TO_VSC);
    in.ki.dwFlags = KEYEVENTF_SCANCODE | (up ? KEYEVENTF_KEYUP : 0);
    UINT n = SendInput(1, &in, sizeof in);
    if (n != 1) printf("[sendkeys] SendInput failed %lu\n", GetLastError());
}

int main(int argc, char** argv)
{
    if (argc < 2) { printf("usage: sendkeys \"ms,vk,hold;...\"\n"); return 2; }
    DWORD t0 = GetTickCount();
    const char* p = argv[1];
    while (p && *p) {
        long ms = 0, vk = 0, hold = 100;
        if (sscanf(p, "%ld,%li,%ld", &ms, &vk, &hold) >= 2) {
            while ((long)(GetTickCount() - t0) < ms) Sleep(10);
            char title[256] = ""; HWND fg = GetForegroundWindow(); if (fg) GetWindowTextA(fg, title, sizeof title);
            printf("[sendkeys] %lu ms: vk 0x%lx down (foreground '%s')\n", GetTickCount() - t0, vk, title); fflush(stdout);
            sendkey((WORD)vk, 0); Sleep(hold); sendkey((WORD)vk, 1);
            printf("[sendkeys] %lu ms: vk 0x%lx up\n", GetTickCount() - t0, vk); fflush(stdout);
        }
        p = strchr(p, ';'); if (p) p++;
    }
    return 0;
}

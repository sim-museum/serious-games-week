// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <windows.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>
#include "../SRC/H/DPLAY.H"

extern "C" HRESULT bob_dplay_create(void** ppv);

extern "C" void sgw_announce_start(const char* game, int port, const char*) {
    printf("  [probe] (announce skipped: %s port %d)\n", game ? game : "?", port);
}
extern "C" void sgw_announce_stop(void) {}
extern "C" void sgw_lan_beacon_start(const char*, int, const char*) {}
extern "C" void sgw_lan_beacon_stop(void) {}
extern "C" int  sgw_configured(void) { return 0; }
struct sockaddr_in;
extern "C" int  sgw_hosts(const char*, struct sockaddr_in*, int) { return 0; }
extern "C" void bob_string_override(unsigned id, const char* text) {
    if (text) printf("  [probe] message %u: %s\n", id, text);
}

static int g_found = 0;
static BOOL FAR PASCAL sess_cb(LPCDPSESSIONDESC2 sd, LPDWORD, DWORD, LPVOID) {
    g_found++;
    printf("  [probe] session found: \"%s\"\n", sd && sd->lpszSessionNameA ? sd->lpszSessionNameA : "(unnamed)");
    return TRUE;
}

int main(int argc, char** argv) {
    const char* mode = argc > 1 ? argv[1] : "solo";
    IDirectPlay4* dp = 0;
    if (bob_dplay_create((void**)&dp) != DP_OK || !dp) { printf("FAIL: no object\n"); return 2; }
    dp->InitializeConnection(0, 0);

    if (!strcmp(mode, "hostloop")) {
        DPSESSIONDESC2 d; memset(&d, 0, sizeof(d));
        d.dwSize = sizeof(d); d.lpszSessionNameA = (char*)"BoB probe session"; d.dwMaxPlayers = 8;
        if (dp->Open(&d, DPOPEN_CREATE) != DP_OK) { printf("FAIL: Open(CREATE)\n"); return 2; }
        DPID pid = 0; DPNAME nm; memset(&nm, 0, sizeof(nm));
        nm.dwSize = sizeof(nm); nm.lpszShortNameA = (char*)"host";
        dp->CreatePlayer(&pid, &nm, 0, 0, 0, 0);
        printf("  [probe] hosting as pid %u; staying up until killed\n", (unsigned)pid);
        fflush(stdout);
        for (;;) {
            DPID f = 0, t = 0; char buf[512]; DWORD n = sizeof(buf);
            if (dp->Receive(&f, &t, 0, buf, &n) == DP_OK) {
                buf[n < sizeof(buf) ? n : sizeof(buf) - 1] = 0;
                printf("  [probe] RECEIVED %u bytes from pid %u: \"%s\"\n",
                       (unsigned)n, (unsigned)f, buf);
                fflush(stdout);
            }
            usleep(100000);
        }
    }

    if (!strcmp(mode, "host")) {
        DPSESSIONDESC2 d; memset(&d, 0, sizeof(d));
        d.dwSize = sizeof(d); d.lpszSessionNameA = (char*)"BoB probe session"; d.dwMaxPlayers = 8;
        if (dp->Open(&d, DPOPEN_CREATE) != DP_OK) { printf("FAIL: Open(CREATE)\n"); return 2; }
        DPID pid = 0; DPNAME nm; memset(&nm, 0, sizeof(nm));
        nm.dwSize = sizeof(nm); nm.lpszShortNameA = (char*)"host";
        dp->CreatePlayer(&pid, &nm, 0, 0, 0, 0);
        printf("  [probe] hosting as pid %u; waiting for a packet\n", (unsigned)pid);
        if (pid != DPID_SERVERPLAYER) { printf("FAIL: host pid is %u, expected %u\n",
                                               (unsigned)pid, (unsigned)DPID_SERVERPLAYER); }
        for (int i = 0; i < 200; i++) {
            DPID f = 0, t = 0; char buf[512]; DWORD n = sizeof(buf);
            if (dp->Receive(&f, &t, 0, buf, &n) == DP_OK) {
                buf[n < sizeof(buf) ? n : sizeof(buf) - 1] = 0;
                printf("  [probe] RECEIVED %u bytes from pid %u: \"%s\"\n", (unsigned)n, (unsigned)f, buf);
                printf("PASS host\n"); dp->Close(); dp->Release(); return 0;
            }
            usleep(100000);
        }
        printf("FAIL: no packet arrived\n"); dp->Close(); dp->Release(); return 1;
    }

    dp->EnumSessions(0, 800, sess_cb, 0, 0);
    if (!strcmp(mode, "solo")) {
        printf("  [probe] solo: %d session(s) found\n", g_found);
        if (g_found == 0) { printf("PASS solo (no host -> 0 sessions, no error)\n"); dp->Release(); return 0; }
        printf("FAIL solo: found a session with no host running\n"); dp->Release(); return 1;
    }
    if (g_found == 0) { printf("FAIL join: no session found\n"); dp->Release(); return 1; }
    DPSESSIONDESC2 d; memset(&d, 0, sizeof(d)); d.dwSize = sizeof(d);
    if (dp->Open(&d, DPOPEN_JOIN) != DP_OK) { printf("FAIL: Open(JOIN)\n"); dp->Release(); return 2; }
    DPID pid = 0; DPNAME nm; memset(&nm, 0, sizeof(nm));
    nm.dwSize = sizeof(nm); nm.lpszShortNameA = (char*)"client";
    dp->CreatePlayer(&pid, &nm, 0, 0, 0, 0);
    printf("  [probe] client pid = %u\n", (unsigned)pid);
    if (pid == DPID_SERVERPLAYER) {
        printf("FAIL: client got pid %u, the same as the host -- ids are not unique\n", (unsigned)pid);
        dp->Close(); dp->Release(); return 1;
    }
    const char* msg = "hello from the client";
    HRESULT r = dp->Send(pid, DPID_SERVERPLAYER, 0, (LPVOID)msg, (DWORD)strlen(msg) + 1);
    printf("  [probe] Send -> %s\n", r == DP_OK ? "DP_OK" : "FAILED");
    dp->Close(); dp->Release();
    return r == DP_OK ? 0 : 1;
}

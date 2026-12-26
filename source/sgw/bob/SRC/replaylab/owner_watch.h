// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#include <cstdio>
#include <cstdlib>
#include <cstring>
#ifdef _WIN32
extern "C" unsigned long long port_proc_start(int pid);
#elif defined(__APPLE__)
#include <libproc.h>
#include <sys/proc_info.h>
#ifndef SZOMB
#define SZOMB 5
#endif
#endif

namespace rl_owner {

inline unsigned long long start_of(long p) {
    if (p <= 0) return 0;
#ifdef _WIN32
    return port_proc_start((int)p);
#elif defined(__APPLE__)
    struct proc_bsdinfo bi;
    if (proc_pidinfo((int)p, PROC_PIDTBSDINFO, 0, &bi, sizeof bi) != (int)sizeof bi || bi.pbi_status == SZOMB) return 0;
    return (unsigned long long)bi.pbi_start_tvsec * 1000000ull + (unsigned long long)bi.pbi_start_tvusec;
#else
    char path[64];
    std::snprintf(path, sizeof path, "/proc/%ld/stat", p);
    FILE* f = std::fopen(path, "r");
    if (!f) return 0;
    char buf[1024];
    size_t n = std::fread(buf, 1, sizeof buf - 1, f);
    std::fclose(f);
    buf[n] = 0;
    const char* s = std::strrchr(buf, ')');
    if (!s) return 0;
    unsigned long long v = 0;
    for (int field = 2; *s && field < 22;) {
        while (*s && *s != ' ') s++;
        while (*s == ' ') s++;
        field++;
        if (field == 22) v = std::strtoull(s, 0, 10);
    }
    return v;
#endif
}

struct Watch {
    long pid = 0;
    unsigned long long start = 0;
    bool active = false;
    unsigned last_ms = 0;
    void init(FILE* log) {
        const char* e = std::getenv("SGW_LAB_OWNER");
        if (!e || std::sscanf(e, "%ld %llu", &pid, &start) != 2 || pid <= 0 || start == 0) return;
        active = true;
        if (log) std::fprintf(log, "[owner] this window closes with its owner, pid %ld\n", pid);
    }
    bool gone() const {
        return active && start_of(pid) != start;
    }
    bool check(unsigned now_ms) {
        if (!active || now_ms - last_ms < 1000) return false;
        last_ms = now_ms;
        return gone();
    }
};

}

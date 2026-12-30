// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <unistd.h>
#include <vector>

#include "rl_pane.h"
#include "scene.h"

using namespace replaylab;

static int fails = 0, checks = 0;
#define CHECK(c) do { checks++; if (!(c)) { fails++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, #c); } } while (0)

static const double CHOICES[] = {0, 2, 5, 10, 30, 60, -1, -2};
static const char* const NAMES[] = {"off", "2 s", "5 s", "10 s", "30 s", "60 s", "so far", "whole flight"};
static const char* HEADER = "FileType=text/acmi/tacview\nFileVersion=2.2\n0,ReferenceTime=1940-08-15T12:00:00Z\n0,DataSource=trails test\n";

static std::string recording() {
    std::string s = HEADER;
    char b[400];
    for (int k = 0; k <= 5000; k++) {
        double t = k * 0.04, a = t * 0.05;
        std::snprintf(b, sizeof b, "#%.2f\n", t); s += b;
        std::snprintf(b, sizeof b, "16ff,T=0|0|3000|20|0|%.1f|%.2f|%.2f|%.1f,Name=Spitfire,Type=Air+FixedWing,Color=Blue,Pilot=Player,IAS=110\n",
                      std::fmod(a * 180 / M_PI + 90, 360.0), 2000.0 * std::cos(a), 2000.0 * std::sin(a), std::fmod(a * 180 / M_PI + 90, 360.0));
        s += b;
        if (k % 5 == 0)
            for (int j = 0; j < 2; j++) {
                std::snprintf(b, sizeof b, "130%d,T=0|0|%d|0|0|0|%.2f|%.2f|0,Name=Bf-109,Type=Air+FixedWing,Color=Red,IAS=120\n", j,
                              3200 + 100 * j, 500.0 + 300 * j, -4000.0 + 120 * t);
                s += b;
            }
    }
    return s;
}

static std::vector<size_t> counts(Scene& sc, double clock, std::vector<double>* ms) {
    std::vector<size_t> n;
    for (double c : CHOICES) {
        sc.opt.trail = c;
        auto t0 = std::chrono::steady_clock::now();
        sc.set_clock(clock);
        auto t1 = std::chrono::steady_clock::now();
        if (ms) ms->push_back(std::chrono::duration<double, std::milli>(t1 - t0).count());
        n.push_back(sc.trail_segments());
    }
    return n;
}

static void check_order(const std::vector<size_t>& n, bool whole_more) {
    CHECK(n[0] == 0);
    for (int i = 1; i < 6; i++) CHECK(n[i] > n[i - 1]);
    CHECK(n[6] >= n[5]);
    if (whole_more) CHECK(n[7] > n[6]); else CHECK(n[7] >= n[6]);
}

static std::string label(int cmd) { char b[96]; rlp_label(cmd, b, sizeof b); return b; }

static std::string slurp(const std::string& p) {
    std::string s;
    if (FILE* f = std::fopen(p.c_str(), "r")) { char b[256]; size_t n; while ((n = std::fread(b, 1, sizeof b, f)) > 0) s.append(b, n); std::fclose(f); }
    return s;
}

int main(int argc, char** argv) {
    const std::string text = recording();
    {
        auto rec = read_text(text);
        Scene sc;
        std::string err;
        Scene::LiveBuildPtr b = Scene::live_prepare(*rec, 0.0, sc.view_params());
        CHECK(sc.live_start(std::move(b), "", &err));
        auto n = counts(sc, 150.0, nullptr);
        std::printf("replay, clock 150 s, 3 aircraft:");
        for (int i = 0; i < 8; i++) std::printf(" %s=%zu", NAMES[i], n[i]);
        std::printf("\n");
        check_order(n, true);
        CHECK(n[1] >= 60 && n[1] <= 80);
        CHECK(n[2] >= 160 && n[2] <= 185);
        Scene lv;
        Scene::LiveBuildPtr lb = Scene::live_prepare(*rec, 30.0, lv.view_params());
        CHECK(lv.live_start(std::move(lb), "", &err));
        double lo, hi;
        lv.t_range(&lo, &hi);
        auto m = counts(lv, hi, nullptr);
        std::printf("live window (30 s), clock at the newest %.1f s:", hi);
        for (int i = 0; i < 8; i++) std::printf(" %s=%zu", NAMES[i], m[i]);
        std::printf("\n");
        CHECK(m[0] == 0);
        for (int i = 1; i < 5; i++) CHECK(m[i] > m[i - 1]);
        CHECK(m[4] == m[5] && m[5] == m[6] && m[7] + lv.ntracks() >= m[6] && m[7] <= m[6]);
    }
    {
        const char* tmp = std::getenv("TMPDIR");
        std::string dir = std::string(tmp && *tmp ? tmp : "/tmp") + "/trails_test." + std::to_string((long)getpid());
        std::string mk = "mkdir -p '" + dir + "'";
        CHECK(std::system(mk.c_str()) == 0);
        std::string acmi = dir + "/rec.acmi", cfg = dir + "/replaylab-settings.txt";
        if (FILE* f = std::fopen(acmi.c_str(), "w")) { std::fputs(text.c_str(), f); std::fclose(f); }
        setenv("REPLAYLAB_SETTINGS", cfg.c_str(), 1);
        unsetenv("REPLAYLAB_TRAILS");
        std::remove(cfg.c_str());
        CHECK(rlp_open(acmi.c_str()) == 1);
        CHECK(label(RLP_TRAILS) == "Trails: 5 s");
        static const char* const CYCLE[] = {"Trails: 10 s", "Trails: 30 s", "Trails: 60 s", "Trails: so far", "Trails: whole flight", "Trails: off",
                                            "Trails: 2 s", "Trails: 5 s"};
        for (const char* want : CYCLE) {
            rlp_cmd(RLP_TRAILS);
            std::string got = label(RLP_TRAILS);
            if (got != want) std::printf("cycle: got '%s' want '%s'\n", got.c_str(), want);
            CHECK(got == want);
        }
        rlp_cmd(RLP_TRAILS_BACK);
        CHECK(label(RLP_TRAILS) == "Trails: 2 s");
        rlp_cmd(RLP_TRAILS_BACK); rlp_cmd(RLP_TRAILS_BACK);
        CHECK(label(RLP_TRAILS) == "Trails: whole flight");
        CHECK(slurp(cfg).find("trails=whole\n") != std::string::npos);
        char st[400];
        rlp_state_text(st, sizeof st);
        CHECK(std::strstr(st, "trails=-2 ") != nullptr);
        rlp_cmd(RLP_TRAILS); rlp_cmd(RLP_TRAILS); rlp_cmd(RLP_TRAILS); rlp_cmd(RLP_TRAILS);
        CHECK(label(RLP_TRAILS) == "Trails: 10 s");
        CHECK(rlp_cmd_by_name("TRAILS") == RLP_TRAILS && rlp_cmd_by_name("TRAILS_BACK") == RLP_TRAILS_BACK);
        CHECK(rlp_open(acmi.c_str()) == 1);
        CHECK(label(RLP_TRAILS) == "Trails: 10 s");
        setenv("REPLAYLAB_TRAILS", "sofar", 1);
        CHECK(rlp_open(acmi.c_str()) == 1);
        CHECK(label(RLP_TRAILS) == "Trails: so far");
        CHECK(slurp(cfg).find("trails=10\n") != std::string::npos);
        setenv("REPLAYLAB_TRAILS", "off", 1);
        CHECK(rlp_open(acmi.c_str()) == 1);
        CHECK(label(RLP_TRAILS) == "Trails: off");
        rlp_state_text(st, sizeof st);
        CHECK(std::strstr(st, "trail_segs=0") != nullptr);
        unsetenv("REPLAYLAB_TRAILS");
        CHECK(rlp_open_live(acmi.c_str()) == 1);
        for (int i = 0; i < 300 && rlp_live_poll() == RLP_LIVE_WAITING; i++) usleep(10000);
        CHECK(rlp_live_state() == RLP_LIVE_LIVE);
        std::vector<std::string> live;
        for (int i = 0; i < 8; i++) { live.push_back(label(RLP_TRAILS)); rlp_cmd(RLP_TRAILS); }
        for (auto& s : live) std::printf("live label: %s\n", s.c_str());
        CHECK(live[0] == "Trails: 10 s" && live[1] == "Trails: 30 s" && live[2] == "Trails: 60 s (max 30 s live)");
        CHECK(live[3] == "Trails: so far (last 30 s live)" && live[4] == "Trails: whole flight (last 30 s live)" && live[5] == "Trails: off");
        rlp_close();
        std::remove(cfg.c_str());
        std::remove(acmi.c_str());
        rmdir(dir.c_str());
    }
    if (argc >= 3) {
        Scene sc;
        std::string err;
        if (!sc.load(argv[1], "", &err)) { std::printf("cannot read %s: %s\n", argv[1], err.c_str()); return 2; }
        double lo, hi;
        sc.t_range(&lo, &hi);
        double clock = lo + std::atof(argv[2]);
        std::vector<double> ms;
        auto n = counts(sc, clock, &ms);
        counts(sc, clock, nullptr);
        ms.clear();
        n = counts(sc, clock, &ms);
        std::printf("%s: %zu aircraft, %.0f s long, clock %.1f s:\n", argv[1], sc.ntracks(), hi - lo, clock - lo);
        for (int i = 0; i < 8; i++) std::printf("  %-13s %7zu segments  update %.2f ms\n", NAMES[i], n[i], ms[i]);
        check_order(n, clock < hi - 1);
    }
    std::printf("%s %d checks, %d failed\n", fails ? "FAIL" : "PASS", checks, fails);
    return fails ? 1 : 0;
}

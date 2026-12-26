// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <cmath>
#include <cstdio>
#include <cstring>
#include <string>
#include <vector>

#include "identity.h"
#include "scene.h"

using namespace replaylab;

static int fails = 0, checks = 0;
#define CHECK(c) do { checks++; if (!(c)) { fails++; std::printf("FAIL %s:%d %s\n", __FILE__, __LINE__, #c); } } while (0)

static int count_lines(const std::string& rep, const std::string& prefix) {
    int n = 0;
    size_t p = 0;
    while (p < rep.size()) {
        size_t e = rep.find('\n', p);
        if (e == std::string::npos) e = rep.size();
        if (rep.compare(p, prefix.size(), prefix) == 0) n++;
        p = e + 1;
    }
    return n;
}
static bool has_line(const std::string& rep, const std::string& s) { return rep.find(s) != std::string::npos; }

static std::string frame_text(int k, bool fields) {
    char b[600];
    double t = k * 0.04;
    std::string s;
    std::snprintf(b, sizeof b, "#%.2f\n", t); s += b;
    std::snprintf(b, sizeof b, "16ff,T=0|0|3000|0|0|0|%.2f|%.2f|0,Name=Hurricane,Type=Air+FixedWing,Color=Blue,Pilot=Player,IAS=100%s\n",
                  1000.0, 1000.0 + 100 * t, fields && k == 0 ? ",Coalition=RAF,Unit=32 Sqn,Section=1,Slot=2,Fuel=80,Ammo=2400,Damaged=0" : "");
    s += b;
    if ((k % 512) % 5 == 0) {
        std::snprintf(b, sizeof b, "1300,T=0|0|3200|0|0|180|%.2f|%.2f|180,Name=Bf-109,Type=Air+FixedWing,Color=Red,IAS=110%s\n",
                      1200.0, 3000.0 - 110 * t, fields && k == 0 ? ",Coalition=Luftwaffe,Unit=I./JG 3,Section=1,Slot=1,Fuel=60,Ammo=1000,Damaged=0" : "");
        s += b;
        if (t < 3.0 - 1e-9) {
            std::snprintf(b, sizeof b, "1301,T=0|0|3200|0|0|180|%.2f|%.2f|180,Name=Bf-109,Type=Air+FixedWing,Color=Red,IAS=110%s\n",
                          1250.0, 3000.0 - 110 * t, fields && k == 0 ? ",Coalition=Luftwaffe,Unit=I./JG 3,Section=1,Slot=2,Fuel=60,Ammo=900,Damaged=1" : "");
            s += b;
        } else if (std::fabs(t - 3.0) < 1e-9) s += "-1301\n";
    }
    return s;
}
static const char* HEADER = "FileType=text/acmi/tacview\nFileVersion=2.2\n0,ReferenceTime=1940-07-10T00:00:00Z\n0,DataSource=label test\n";

int main() {
    {
        std::string text = HEADER;
        Scene sc;
        bool started = false;
        int frames_shown = 0, missing_new = 0, missing_old = 0, edge_above_ai = 0;
        double prev_edge = -1;
        for (int k = 0; k <= 560; k++) {
            text += frame_text(k, true);
            if (k < 10) continue;
            auto rec = read_text(text);
            Scene::LiveBuildPtr b = Scene::live_prepare(*rec, 30.0, sc.view_params());
            std::string err;
            if (!started) { sc.opt.labels = true; CHECK(sc.live_start(std::move(b), "", &err)); started = true; }
            else CHECK(sc.live_adopt(std::move(b), false, &err));
            double lo, hi;
            sc.t_range(&lo, &hi);
            double edge = sc.follow_edge(hi);
            const RawObject* ai = rec->find("1300");
            if (ai && edge > ai->t.back() + 1e-9) edge_above_ai++;
            double from = prev_edge < 0 ? edge - 0.2 : prev_edge;
            for (double c = from; c <= edge + 1e-9; c += 0.005) {
                sc.set_clock(c);
                std::string rep = sc.label_report();
                int want = c <= 2.8 + 1e-9 ? 3 : 2;
                frames_shown++;
                if (count_lines(rep, "label ") < want) missing_new++;
            }
            for (double c = hi - 0.16; c <= hi + 1e-9; c += 0.005) {
                sc.set_clock(c);
                if (!has_line(sc.label_report(), "label Schwarm 1, Rotte 1, leader")) missing_old++;
            }
            prev_edge = edge;
        }
        std::printf("flicker: %d clocks shown up to follow_edge, %d with a label missing; old edge (newest frame): %d clocks without the 109's label; edge past the 109's last sample %d times\n",
                    frames_shown, missing_new, missing_old, edge_above_ai);
        CHECK(frames_shown > 500);
        CHECK(missing_new == 0);
        CHECK(edge_above_ai == 0);
        CHECK(missing_old > 0);
    }
    {
        std::string text = HEADER;
        for (int k = 0; k <= 100; k++) text += frame_text(k, true);
        auto rec = read_text(text);
        std::vector<RawObject*> air = rec->aircraft();
        auto ids = assign(air);
        std::printf("names: 16ff \"%s\" %s, 1300 \"%s\" %s, 1301 \"%s\" %s\n", ids["16ff"].display.c_str(), ids["16ff"].colour.c_str(),
                    ids["1300"].display.c_str(), ids["1300"].colour.c_str(), ids["1301"].display.c_str(), ids["1301"].colour.c_str());
        CHECK(ids["16ff"].display == "Red 2 (you)");
        CHECK(ids["1300"].display == "Schwarm 1, Rotte 1, leader");
        CHECK(ids["1301"].display == "Schwarm 1, Rotte 1, wingman");
        bool blue = false, red1 = false, red2 = false;
        for (auto c : BLUE_SHADES) blue |= ids["16ff"].colour == c;
        for (auto c : RED_SHADES) { red1 |= ids["1300"].colour == c; red2 |= ids["1301"].colour == c; }
        CHECK(blue && red1 && red2);
        CHECK(ids["1300"].colour == ids["1301"].colour);
        std::string swapped = text;
        for (size_t p; (p = swapped.find("Color=Red")) != std::string::npos;) swapped.replace(p, 9, "Color=XXX");
        for (size_t p; (p = swapped.find("Color=Blue")) != std::string::npos;) swapped.replace(p, 10, "Color=Red");
        for (size_t p; (p = swapped.find("Color=XXX")) != std::string::npos;) swapped.replace(p, 9, "Color=Blue");
        auto rec2 = read_text(swapped);
        auto ids2 = assign(rec2->aircraft());
        CHECK(ids2["1300"].colour == ids["1300"].colour && ids2["16ff"].colour == ids["16ff"].colour);
        std::string bare = HEADER;
        for (int k = 0; k <= 20; k++) bare += frame_text(k, false);
        auto rec3 = read_text(bare);
        auto ids3 = assign(rec3->aircraft());
        std::printf("no fields: \"%s\" \"%s\" \"%s\"\n", ids3["16ff"].display.c_str(), ids3["1300"].display.c_str(), ids3["1301"].display.c_str());
        CHECK(ids3["16ff"].display == "Hurricane (you)");
        CHECK(ids3["1300"].display == "Bf 109 no. 1" && ids3["1301"].display == "Bf 109 no. 2");
        CHECK(bob_place("RAF", "fighter", 3, 1, 3) == "Blue 1");
        CHECK(bob_place("RAF", "fighter", 4, 3, 3) == "Green 3");
        CHECK(bob_place("Luftwaffe", "fighter", 2, 4, 4) == "Schwarm 2, Rotte 2, wingman");
        CHECK(bob_place("Luftwaffe", "fighter", 3, 1, 2) == "Schwarm 2, Rotte 1, leader");
        CHECK(bob_place("Luftwaffe", "bomber", 2, 3, 3) == "Kette 2, No. 3");
        CHECK(bob_place("RAF", "fighter", 0, 1, 3) == "");
        std::string two = text;
        for (size_t p; (p = two.find("Unit=I./JG 3,Section=1,Slot=2")) != std::string::npos;) two.replace(p, 29, "Unit=II./JG 3,Section=1,Slot=2");
        auto ids4 = assign(read_text(two)->aircraft());
        CHECK(ids4["1300"].display == "I./JG 3 Schwarm 1, Rotte 1, leader");
        CHECK(ids4["16ff"].display == "Red 2 (you)");
        Scene sc;
        std::string err;
        Scene::LiveBuildPtr b = Scene::live_prepare(*rec, 0.0, sc.view_params());
        CHECK(sc.live_start(std::move(b), "", &err));
        sc.opt.labels = false; sc.opt.details = false;
        sc.set_clock(2.0);
        std::string r0 = sc.label_report();
        CHECK(count_lines(r0, "label ") == 0 && count_lines(r0, "details ") == 0);
        sc.opt.labels = true;
        sc.set_clock(2.0);
        std::string r1 = sc.label_report();
        std::printf("labels on at 2.0 s:\n%s", r1.c_str());
        CHECK(count_lines(r1, "label ") == 3);
        CHECK(r1.find(" / ") == std::string::npos);
        sc.opt.details = true;
        sc.set_clock(2.0);
        std::string r2 = sc.label_report();
        std::printf("details on at 2.0 s:\n%s", r2.c_str());
        CHECK(has_line(r2, "details Red 2 (you)"));
        CHECK(has_line(r2, "details Hurricane, 32 Sqn (RAF)"));
        CHECK(has_line(r2, "details Speed 194 knots indicated"));
        CHECK(has_line(r2, "details Altitude 9,843 ft"));
        CHECK(has_line(r2, "details Heading 000"));
        CHECK(has_line(r2, "details Fuel 80%, ammunition 2,400 rounds"));
        CHECK(has_line(r2, "details Status: no damage"));
        sc.opt.secondary = sc.find_track("1301");
        sc.set_clock(2.0);
        std::string r3 = sc.label_report();
        CHECK(has_line(r3, "details Schwarm 1, Rotte 1, wingman"));
        CHECK(has_line(r3, "details Bf 109, I./JG 3 (Luftwaffe)"));
        CHECK(has_line(r3, "details Status: damaged"));
    }
    std::printf("%s: %d checks, %d failed\n", fails ? "FAIL" : "PASS", checks, fails);
    return fails ? 1 : 0;
}

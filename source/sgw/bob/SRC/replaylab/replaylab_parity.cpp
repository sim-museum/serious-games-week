// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <cstdio>
#include <cstdlib>
#include <exception>
#include <set>

#include "acmi.h"
#include "identity.h"
#include "terrain.h"
#include "track.h"

using namespace replaylab;

static void num(double v) {
    if (std::isnan(v)) std::printf(" nan"); else std::printf(" %.17g", v);
}

int main(int argc, char** argv) {
    if (argc < 2) { std::fprintf(stderr, "usage: %s FILE.acmi [HMAP.bin]\n", argv[0]); return 2; }
    try {
        auto rec = read(argv[1]);
        auto air = rec->aircraft();
        std::printf("REC objects=%zu aircraft=%zu projectiles=%zu events=%zu", rec->objects.size(), air.size(), rec->projectiles().size(), rec->events.size());
        num(rec->ref_lon); num(rec->ref_lat); std::printf("\n");
        auto ids = assign(air);
        for (RawObject* o : air) {
            const Identity& d = ids[o->id];
            std::printf("ID %s|%s|%s|%s|%s|%d|%d|%s|%d|%s|%zu\n", o->id.c_str(), d.display.c_str(), d.colour.c_str(), kind_of(o->name()).c_str(),
                        d.side.c_str(), d.flight, d.element, d.role.c_str(), d.player ? 1 : 0, d.group.c_str(), o->t.size());
        }
        auto hm = provider_for(rec->globals, argc > 2 ? argv[2] : "");
        std::printf("TERRAIN %s\n", hm ? "loaded" : "none");
        if (hm) {
            const double pts[][2] = {{413593.91, 890149.14}, {411323.91, 895782.06}, {0, 0}, {-5000, 3000}, {500000, 700000},
                                     {300000.5, 800000.25}, {1e7, 1e7}, {-1e7, -1e7}, {420000, 880000}, {380000, 920000}};
            for (auto& p : pts) { std::printf("TG %.17g %.17g", p[0], p[1]); num(hm->height_at(p[0], p[1])); std::printf("\n"); }
        }
        int shown = 0;
        std::set<std::string> done;
        for (RawObject* o : air) {
            bool player = ids[o->id].player;
            if (o->t.empty() || (shown >= 6 && !player) || done.count(o->id)) continue;
            done.insert(o->id); shown++;
            Track tr(*o);
            double t0 = tr.t.front(), t1 = tr.t.back(), dur = t1 - t0;
            std::printf("TRK %s|%s|%zu|%zu|%s|",o->id.c_str(), tr.label.c_str(), tr.t.size(), tr.segments.size(), tr.frame.c_str());
            num(t0); num(t1); std::printf("\n");
            std::vector<double> times;
            for (int k = 0; k <= 8; k++) times.push_back(t0 + k * (dur / 8.0));
            times.push_back(t0 - 1.0); times.push_back(t1 + 1.0); times.push_back(t0 + dur / 2 + 0.0137);
            for (double t : times) {
                std::printf("AT %s", o->id.c_str()); num(t); std::printf(" %d\n", at_clock(tr, t) ? 1 : 0);
                for (auto& name : tr.channels()) { std::printf("CH %s", o->id.c_str()); num(t); std::printf(" %s", name.c_str()); num(tr.at(name, t)); std::printf("\n"); }
                Attitude a = attitude_at(tr, t);
                std::printf("ATT %s", o->id.c_str()); num(t); num(a.yaw); num(a.pitch); num(a.roll); std::printf("\n");
                if (hm) {
                    double x = tr.at("x", t), y = tr.at("y", t);
                    std::printf("TH %s", o->id.c_str()); num(t);
                    if (std::isfinite(x) && std::isfinite(y)) num(hm->height_at(x, y)); else num(NaN);
                    std::printf("\n");
                }
            }
            for (size_t i : {size_t(0), tr.t.size() / 2, tr.t.size() - 1}) {
                Attitude a = attitude_idx(tr, i);
                std::printf("ATI %s %zu", o->id.c_str(), i); num(a.yaw); num(a.pitch); num(a.roll); std::printf("\n");
            }
            for (auto& s : tr.segments) std::printf("SEG %s %zu %zu\n", o->id.c_str(), s.first, s.second);
        }
    } catch (const std::exception& e) {
        std::fprintf(stderr, "error: %s\n", e.what());
        return 1;
    }
    return 0;
}

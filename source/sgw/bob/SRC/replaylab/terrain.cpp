// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "terrain.h"

#include <algorithm>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <stdexcept>

namespace replaylab {

const char* const MA_HMAP_DEFAULT = "landscap/mahmap1.bin";
const char* const BOB_HMAP_DEFAULT = "bobhmap1.bin";
const char* const FF_HMAP_DEFAULT = "ffhmap1.bin";

double HeightGrid::height_at(double u, double v) const {
    double fi = std::nearbyint((u - u0) / cell - 0.5), fj = std::nearbyint((v - v0) / cell - 0.5);
    long i = fi < 0 ? 0 : (fi > nx - 1 ? nx - 1 : (long)fi);
    long j = fj < 0 ? 0 : (fj > nz - 1 ? nz - 1 : (long)fj);
    uint16_t raw = h[(size_t)j * nx + i];
    return (has_unknown && raw == unknown) ? 0.0 : (double)raw;
}

void HeightGrid::colour(double hh, double rgb[3]) const {
    static const double sea[3] = {0.30, 0.49, 0.70}, low[3] = {0.52, 0.72, 0.42}, mid[3] = {0.62, 0.55, 0.38}, high[3] = {0.78, 0.77, 0.74};
    if (hh <= 0.0) { std::memcpy(rgb, sea, sizeof sea); return; }
    double t = std::min(std::max(hh / 1600.0, 0.0), 1.0);
    for (int k = 0; k < 3; k++)
        rgb[k] = t < 0.5 ? low[k] + (mid[k] - low[k]) * (t / 0.5) : mid[k] + (high[k] - mid[k]) * ((t - 0.5) / 0.5);
}

std::unique_ptr<HeightGrid> load_mahm(const std::string& path) {
    FILE* f = std::fopen(path.c_str(), "rb");
    if (!f) throw std::runtime_error("cannot open " + path);
    unsigned char hdr[22];
    if (std::fread(hdr, 1, 22, f) != 22 || std::memcmp(hdr, "MAHM1\0", 6) != 0) {
        std::fclose(f);
        throw std::runtime_error(path + " is not a MAHM1 height grid");
    }
    auto rd = [&](int o) { return (int32_t)((uint32_t)hdr[o] | (uint32_t)hdr[o + 1] << 8 | (uint32_t)hdr[o + 2] << 16 | (uint32_t)hdr[o + 3] << 24); };
    int32_t x0 = rd(6), nxb = rd(10), nzb = rd(14), s = rd(18);
    std::unique_ptr<HeightGrid> g(new HeightGrid);
    g->nx = nxb * s; g->nz = nzb * s;
    size_t n = (size_t)g->nx * (size_t)g->nz;
    std::vector<unsigned char> raw(n * 2);
    size_t got = std::fread(raw.data(), 1, raw.size(), f);
    std::fclose(f);
    if (got != raw.size()) throw std::runtime_error(path + ": truncated height grid");
    g->h.resize(n);
    for (size_t i = 0; i < n; i++) g->h[i] = (uint16_t)(raw[2 * i] | raw[2 * i + 1] << 8);
    g->cell = 1310.72 / s;
    g->u0 = (double)x0 * 1310.72;
    g->v0 = 0.0;
    return g;
}

std::unique_ptr<HeightGrid> provider_for(const std::map<std::string, std::string>& globals, const std::string& path) {
    auto it = globals.find("DataSource");
    std::string src = it == globals.end() ? "" : it->second;
    struct G { const char* game; const char* env; const char* def; };
    static const G games[] = {{"MiG Alley", "REPLAYLAB_MA_HMAP", MA_HMAP_DEFAULT},
                              {"Battle of Britain", "REPLAYLAB_BOB_HMAP", BOB_HMAP_DEFAULT},
                              {"FreeFalcon", "REPLAYLAB_FF_HMAP", FF_HMAP_DEFAULT}};
    for (auto& g : games) {
        if (src.find(g.game) == std::string::npos) continue;
        const char* e = std::getenv(g.env);
        std::string p = !path.empty() ? path : ((e && *e) ? e : g.def);
        std::vector<std::string> cands{p};
        if (path.empty() && !(e && *e) && std::string(g.game) == "MiG Alley") {
            const char* dc = std::getenv("MA_DRIVE_C");
            if (dc && *dc) cands.push_back(std::string(dc) + "/rowan/mig/" + g.def);
        }
        for (auto& c : cands) {
            FILE* f = std::fopen(c.c_str(), "rb");
            if (f) { std::fclose(f); std::fprintf(stderr, "[replaylab] terrain grid %s\n", c.c_str()); return load_mahm(c); }
        }
    }
    return nullptr;
}

}

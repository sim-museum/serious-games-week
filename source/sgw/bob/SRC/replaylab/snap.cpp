// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <SDL.h>

#include <algorithm>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>

#include "analysis_panel.h"
#include "glrender.h"
#include "scene.h"

#ifdef __APPLE__
#include <OpenGL/gl.h>
#else
#include <GL/gl.h>
#endif

using namespace replaylab;

static uint32_t crc_table[256];
static void crc_init() {
    for (uint32_t n = 0; n < 256; n++) {
        uint32_t c = n;
        for (int k = 0; k < 8; k++) c = c & 1 ? 0xEDB88320u ^ (c >> 1) : c >> 1;
        crc_table[n] = c;
    }
}
static uint32_t crc(const unsigned char* p, size_t n, uint32_t c = 0xFFFFFFFFu) {
    for (size_t i = 0; i < n; i++) c = crc_table[(c ^ p[i]) & 255] ^ (c >> 8);
    return c;
}
static void be32(std::vector<unsigned char>& v, uint32_t x) {
    for (int i = 3; i >= 0; i--) v.push_back((unsigned char)(x >> (8 * i)));
}
static void chunk(FILE* f, const char* type, const std::vector<unsigned char>& data) {
    std::vector<unsigned char> b;
    be32(b, (uint32_t)data.size());
    b.insert(b.end(), type, type + 4);
    b.insert(b.end(), data.begin(), data.end());
    uint32_t c = crc(b.data() + 4, b.size() - 4) ^ 0xFFFFFFFFu;
    be32(b, c);
    std::fwrite(b.data(), 1, b.size(), f);
}
static bool write_png(const char* path, const std::vector<unsigned char>& rgba, int w, int h) {
    crc_init();
    FILE* f = std::fopen(path, "wb");
    if (!f) return false;
    static const unsigned char sig[8] = {137, 80, 78, 71, 13, 10, 26, 10};
    std::fwrite(sig, 1, 8, f);
    std::vector<unsigned char> ihdr;
    be32(ihdr, w); be32(ihdr, h);
    ihdr.push_back(8); ihdr.push_back(2); ihdr.push_back(0); ihdr.push_back(0); ihdr.push_back(0);
    chunk(f, "IHDR", ihdr);
    std::vector<unsigned char> raw;
    for (int y = 0; y < h; y++) {
        raw.push_back(0);
        const unsigned char* row = &rgba[(size_t)(h - 1 - y) * w * 4];
        for (int x = 0; x < w; x++) { raw.push_back(row[4 * x]); raw.push_back(row[4 * x + 1]); raw.push_back(row[4 * x + 2]); }
    }
    std::vector<unsigned char> z = {0x78, 0x01};
    size_t pos = 0;
    while (pos < raw.size()) {
        size_t n = std::min<size_t>(65535, raw.size() - pos);
        z.push_back(pos + n == raw.size());
        z.push_back(n & 255); z.push_back(n >> 8); z.push_back(~n & 255); z.push_back((~n >> 8) & 255);
        z.insert(z.end(), raw.begin() + pos, raw.begin() + pos + n);
        pos += n;
    }
    uint32_t a = 1, b = 0;
    for (unsigned char c : raw) { a = (a + c) % 65521; b = (b + a) % 65521; }
    be32(z, (b << 16) | a);
    chunk(f, "IDAT", z);
    chunk(f, "IEND", {});
    std::fclose(f);
    return true;
}

int main(int argc, char** argv) {
    std::string file, out = "snap.png", hmap;
    int W = 1000, H = 560;
    double at = -1e300;
    bool have_at = false, dump = false, labels_report = false;
    std::string camera = "external", frame = "fight", prim, sec, vectors, panel;
    SceneOptions o;
    int size_idx = 2;
    for (int i = 1; i < argc; i++) {
        std::string a = argv[i];
        auto next = [&]() -> std::string { return i + 1 < argc ? argv[++i] : ""; };
        if (a == "--out") out = next();
        else if (a == "--at") { at = std::atof(next().c_str()); have_at = true; }
        else if (a == "--size") std::sscanf(next().c_str(), "%dx%d", &W, &H);
        else if (a == "--camera") camera = next();
        else if (a == "--frame") frame = next();
        else if (a == "--terrain") hmap = next();
        else if (a == "--primary") prim = next();
        else if (a == "--secondary") sec = next();
        else if (a == "--distance") o.distance = std::atof(next().c_str());
        else if (a == "--zoom") o.distance = std::atof(next().c_str());
        else if (a == "--glyph") o.glyph_frac = std::atof(next().c_str());
        else if (a == "--aircraft-size") size_idx = std::atoi(next().c_str());
        else if (a == "--vectors") vectors = next();
        else if (a == "--dogfight") { std::string d = next(); o.dogfight = d == "centered" ? 1 : d == "lookat" ? 2 : d == "lookforward" ? 3 : 0; }
        else if (a == "--no-overlay") o.overlay = false;
        else if (a == "--units") o.metric = next() == "mks";
        else if (a == "--no-shots") o.shots = false;
        else if (a == "--no-lift") o.lift = false;
        else if (a == "--dump") dump = true;
        else if (a == "--trails") {
            std::string v = next();
            o.trail = v == "off" ? 0.0 : v == "sofar" ? -1.0 : v == "whole" ? -2.0 : std::atof(v.c_str());
        }
        else if (a == "--no-labels") o.labels = false;
        else if (a == "--details") o.details = true;
        else if (a == "--labels-report") labels_report = true;
        else if (a == "--panel") panel = next();
        else if (a[0] != '-') file = a;
    }
    if (file.empty()) { std::fprintf(stderr, "usage: replaylab_snap FILE [--at T] [--camera c] [--size WxH] [--out PNG] ...\n"); return 2; }
    static const double SIZES[5] = {1.0, 3.0, 10.0, 30.0, 0.0};
    o.size_mult = SIZES[size_idx < 0 || size_idx > 4 ? 2 : size_idx];
    o.mode = camera == "cockpit" ? CamMode::Cockpit : camera == "satellite" ? CamMode::Satellite : camera == "free" ? CamMode::Free : CamMode::External;
    o.frame_fight = frame == "fight";
    for (const char* v : {"heading", "course", "los"})
        if (vectors.find(v) != std::string::npos) (v[0] == 'h' ? o.head : v[0] == 'c' ? o.course : o.los) = true;

    Scene sc;
    sc.opt = o;
    std::string err;
    if (!sc.load(file, hmap, &err)) { std::fprintf(stderr, "load: %s\n", err.c_str()); return 1; }
    auto idx_of = [&](const std::string& key) {
        return sc.find_track(key);
    };
    if (!prim.empty()) sc.opt.primary = idx_of(prim);
    if (!sec.empty()) sc.opt.secondary = idx_of(sec);
    sc.set_mode(o.mode);
    if (have_at) sc.set_clock(at);

    if (SDL_Init(SDL_INIT_VIDEO) != 0) { std::fprintf(stderr, "SDL_Init: %s\n", SDL_GetError()); return 1; }
    SDL_GL_SetAttribute(SDL_GL_DEPTH_SIZE, 24);
    SDL_Window* win = SDL_CreateWindow("replaylab", 0, 0, W, H, SDL_WINDOW_OPENGL | SDL_WINDOW_HIDDEN);
    if (!win) { std::fprintf(stderr, "window: %s\n", SDL_GetError()); return 1; }
    SDL_GLContext ctx = SDL_GL_CreateContext(win);
    if (!ctx) { std::fprintf(stderr, "context: %s\n", SDL_GetError()); return 1; }
    Frame fr;
    if (!panel.empty()) {
        AnalysisPanel ap;
        ap.attach(&sc);
        std::string m = panel.substr(0, panel.find(':'));
        ap.mode = m == "plots" ? AnalysisPanel::PLOTS : m == "time" ? AnalysisPanel::CMP_TIME : m == "dist" ? AnalysisPanel::CMP_DIST :
                  m == "place" ? AnalysisPanel::CMP_PLACE : m == "runway" ? AnalysisPanel::CMP_RUNWAY : AnalysisPanel::LANDING;
        if (panel.find(':') != std::string::npos) ap.group = std::atoi(panel.c_str() + panel.find(':') + 1) % AnalysisPanel::NGROUPS;
        fr = ap.frame(W, H);
    } else fr = sc.frame(W, H);
    gl_render(fr);
    std::vector<unsigned char> px((size_t)W * H * 4);
    glPixelStorei(GL_PACK_ALIGNMENT, 1);
    glReadPixels(0, 0, W, H, GL_RGBA, GL_UNSIGNED_BYTE, px.data());
    if (!write_png(out.c_str(), px, W, H)) { std::fprintf(stderr, "cannot write %s\n", out.c_str()); return 1; }
    std::printf("[replaylab_snap] %s %dx%d clock %.2f items %zu overlay %zu  GL %s / %s\n", out.c_str(), W, H, sc.clock(),
                fr.items.size(), fr.overlay.size(), (const char*)glGetString(GL_VERSION), (const char*)glGetString(GL_RENDERER));
    if (labels_report) std::printf("%s", sc.label_report().c_str());
    if (dump) {
        std::printf("%s\n", sc.describe().c_str());
        for (const Prim& p : fr.overlay)
            if (p.kind == Prim::Text) std::printf("text %.1f %.1f px %.2f face %d \"%s\"\n", p.x, p.y, p.px, (int)p.face, p.text.c_str());
            else if (p.kind == Prim::Line && p.dash) std::printf("dashline %.2f %.2f %.2f %.2f\n", p.x, p.y, p.w, p.h);
    }
    SDL_GL_DeleteContext(ctx);
    SDL_DestroyWindow(win);
    SDL_Quit();
    return 0;
}

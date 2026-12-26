// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <SDL.h>

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <sys/stat.h>
#include <sys/time.h>
#include <vector>

#include "font.h"
#include "glrender.h"
#include "rl_pane.h"
#include "owner_watch.h"

#ifdef __APPLE__
#include <OpenGL/gl.h>
#else
#include <GL/gl.h>
#endif

using namespace replaylab;

namespace {

struct Btn { int cmd; double x, y, w, h; std::string label; };

const int ROW_H = 30, SLIDER_H = 28, HITS_H = 22;
int g_mx = -1000, g_my = -1000;
int g_hover = -1;
FILE* g_cmdlog = nullptr;

void rgba(float* c, float r, float g, float b, float a = 1) { c[0] = r; c[1] = g; c[2] = b; c[3] = a; }

struct Ui {
    std::vector<Btn> btns;
    int bar_h = ROW_H + 6;
    int W = 0, H = 0;
    double sx0 = 0, sx1 = 1;
    int panel_h = 0;
    int hits_h = 0;
};

void add_rect(Frame& f, double x, double y, double w, double h, const float* fill, const float* stroke = nullptr, float sw = 0) {
    Prim p; p.kind = Prim::Rect; p.x = x; p.y = y; p.w = w; p.h = h;
    std::memcpy(p.fill, fill, sizeof p.fill);
    if (stroke) { std::memcpy(p.stroke, stroke, sizeof p.stroke); p.sw = sw; }
    f.overlay.push_back(p);
}

void add_text(Frame& f, double x, double baseline, const std::string& s, const float* col, Face face = SANS, double px = 13) {
    Prim p; p.kind = Prim::Text; p.x = x; p.y = baseline; p.text = s; p.face = face; p.px = px;
    std::memcpy(p.stroke, col, sizeof p.stroke);
    f.overlay.push_back(p);
}

double wall_unix() {
    struct timeval tv;
    gettimeofday(&tv, nullptr);
    return (double)tv.tv_sec + tv.tv_usec * 1e-6;
}

std::string mmss(double s) {
    if (s < 0) s = 0;
    char b[32];
    std::snprintf(b, sizeof b, "%d:%04.1f", (int)(s / 60), std::fmod(s, 60.0));
    return b;
}

void layout(Ui& ui) {
    ui.btns.clear();
    static const int CMDS[] = {RLP_PLAY, RLP_GOLIVE, RLP_CAMERA, RLP_PRIMARY, RLP_SECONDARY, RLP_AUTOTARGET, RLP_HUD, RLP_UNITS, RLP_PLOTS, RLP_PLOTSET,
                               RLP_SPEED_DOWN, RLP_SPEED_UP, RLP_RESTART, RLP_FIGHT, RLP_LABELS, RLP_DETAILS, RLP_TRAILS};
    double x = 6, y = 4;
    const double right_reserve = 120;
    for (int c : CMDS) {
        if (c == RLP_PLOTSET && !rlp_panel_active()) continue;
        char lab[96];
        rlp_label(c, lab, sizeof lab);
        if (!lab[0]) continue;
        double w = text_width(lab, SANS, 13) + 18;
        if (x + w > ui.W - right_reserve && x > 6) { x = 6; y += ROW_H; }
        ui.btns.push_back({c, x, y, w, (double)ROW_H - 4, lab});
        x += w + 4;
    }
    ui.bar_h = (int)(y + ROW_H + 2);
    ui.panel_h = rlp_fight_open() ? std::max(240, ui.H * 45 / 100) : rlp_panel_active() ? std::max(150, ui.H * 3 / 10) : 0;
    ui.hits_h = rlp_hit_count() > 0 ? HITS_H : 0;
}

double hit_x(const Ui& ui, double t, double lo, double hi) { return ui.sx0 + (hi > lo ? std::min(1.0, std::max(0.0, (t - lo) / (hi - lo))) : 0.0) * (ui.sx1 - ui.sx0); }
bool hit_in_range(double t, double lo, double hi) { return t >= lo - 1.0 && t <= hi + 1.0; }

int hit_near(const Ui& ui, double mx) {
    double now, lo, hi;
    rlp_time(&now, &lo, &hi);
    int best = -1;
    double bd = 7.5;
    for (int i = 0; i < rlp_hit_count(); i++) {
        double t0;
        rlp_hit(i, &t0, 0, 0, 0);
        if (!hit_in_range(t0, lo, hi)) continue;
        double d = std::fabs(hit_x(ui, t0, lo, hi) - mx);
        if (d < bd) { bd = d; best = i; }
    }
    return best;
}

bool in_hit_strip(const Ui& ui, int my) { return ui.hits_h > 0 && my >= ui.H - SLIDER_H - ui.hits_h && my < ui.H - SLIDER_H; }

void draw_hits(const Ui& ui) {
    if (ui.hits_h <= 0) return;
    Frame f;
    f.w = ui.W; f.h = ui.hits_h;
    f.bg[0] = 0.07f; f.bg[1] = 0.08f; f.bg[2] = 0.11f;
    double now, lo, hi;
    rlp_time(&now, &lo, &hi);
    float txt[4]; rgba(txt, 0.82f, 0.85f, 0.9f);
    int shown = 0;
    double base = ui.hits_h / 2 + font_ascent(SANS, 12) / 2 - 1;
    for (int pass = 0; pass < 2; pass++)
        for (int i = 0; i < rlp_hit_count(); i++) {
            double t0;
            unsigned rgb;
            int pl = 0;
            rlp_hit(i, &t0, 0, 0, 0);
            rlp_hit_target(i, &rgb, &pl);
            if (pl != pass || !hit_in_range(t0, lo, hi)) continue;
            shown++;
            double x = hit_x(ui, t0, lo, hi), s = pl ? 7 : 5.5;
            Prim p; p.kind = Prim::Poly;
            p.pts = {x, 2.5, x - s, 2.5 + 2 * s, x + s, 2.5 + 2 * s};
            rgba(p.fill, ((rgb >> 16) & 255) / 255.f, ((rgb >> 8) & 255) / 255.f, (rgb & 255) / 255.f);
            if (pl) { rgba(p.stroke, 1, 1, 1); p.sw = 2; } else { rgba(p.stroke, 0.08f, 0.08f, 0.08f); p.sw = 1; }
            if (i == g_hover) { rgba(p.stroke, 1, 0.92f, 0.3f); p.sw = 2; }
            f.overlay.push_back(p);
        }
    {   static int last_shown = -1, last_total = -1;
        if (g_cmdlog && (shown != last_shown || rlp_hit_count() != last_total)) {
            last_shown = shown; last_total = rlp_hit_count();
            std::fprintf(g_cmdlog, "%.3f icons shown=%d total=%d\n", wall_unix(), shown, last_total); std::fflush(g_cmdlog);
        } }
    char lab[48];
    std::snprintf(lab, sizeof lab, "hits %d", rlp_hit_count());
    add_text(f, 8, base, lab, txt, SANS, 12);
    gl_render(f, 0, SLIDER_H);
}

void draw_hit_popup(const Ui& ui) {
    if (g_hover < 0 || ui.hits_h <= 0) return;
    char tx[200];
    rlp_hit(g_hover, 0, 0, tx, sizeof tx);
    double tw = text_width(tx, SANS, 13) + 14, qx = std::min<double>(g_mx + 8, ui.W - 2 - tw);
    if (qx < 2) qx = 2;
    Frame f;
    f.w = (int)tw; f.h = 22;
    f.bg[0] = 0.56f; f.bg[1] = 0.88f; f.bg[2] = 1.0f;
    float dark[4];
    rgba(dark, 0.08f, 0.08f, 0.1f);
    add_text(f, 7, 15, tx, dark, SANS, 13);
    gl_render(f, (int)qx, SLIDER_H + ui.hits_h);
}

void draw_bar(const Ui& ui, int state) {
    Frame f;
    f.w = ui.W; f.h = ui.bar_h;
    f.bg[0] = 0.10f; f.bg[1] = 0.11f; f.bg[2] = 0.14f;
    float fill[4], edge[4], txt[4];
    rgba(txt, 0.92f, 0.92f, 0.92f);
    rgba(edge, 0.45f, 0.50f, 0.58f);
    for (const Btn& b : ui.btns) {
        rgba(fill, 0.19f, 0.22f, 0.29f);
        add_rect(f, b.x, b.y, b.w, b.h, fill, edge, 1);
        add_text(f, b.x + 9, b.y + b.h / 2 + font_ascent(SANS, 13) / 2 - 1, b.label, txt);
    }
    const char* badge = state == RLP_LIVE_WAITING ? "WAITING" : state == RLP_LIVE_ENDED ? "ENDED" : rlp_live_following() ? "LIVE" : "PAUSED";
    float bf[4];
    if (state == RLP_LIVE_LIVE && rlp_live_following()) rgba(bf, 0.80f, 0.12f, 0.12f);
    else if (state == RLP_LIVE_ENDED) rgba(bf, 0.25f, 0.30f, 0.38f);
    else rgba(bf, 0.62f, 0.45f, 0.08f);
    double bw = text_width(badge, SANS_BOLD, 14) + 22;
    add_rect(f, ui.W - bw - 8, 5, bw, ROW_H - 4, bf);
    float white[4]; rgba(white, 1, 1, 1);
    add_text(f, ui.W - bw - 8 + 11, 5 + (ROW_H - 4) / 2 + font_ascent(SANS_BOLD, 14) / 2 - 1, badge, white, SANS_BOLD, 14);
    gl_render(f, 0, ui.H - ui.bar_h);
}

void draw_slider(Ui& ui, int state) {
    Frame f;
    f.w = ui.W; f.h = SLIDER_H;
    f.bg[0] = 0.10f; f.bg[1] = 0.11f; f.bg[2] = 0.14f;
    double now, lo, hi, t0 = 0;
    rlp_time(&now, &lo, &hi);
    double clk, newest;
    rlp_live_info(&clk, &newest, &t0);
    float track[4], thumb[4], txt[4];
    rgba(track, 0.30f, 0.34f, 0.42f); rgba(thumb, 0.90f, 0.90f, 0.92f); rgba(txt, 0.82f, 0.85f, 0.9f);
    ui.sx0 = 70; ui.sx1 = ui.W - 190;
    if (ui.sx1 < ui.sx0 + 40) ui.sx1 = ui.sx0 + 40;
    add_rect(f, ui.sx0, SLIDER_H / 2 - 2, ui.sx1 - ui.sx0, 4, track);
    double u = hi > lo ? (now - lo) / (hi - lo) : 1;
    add_rect(f, ui.sx0 + u * (ui.sx1 - ui.sx0) - 4, SLIDER_H / 2 - 8, 8, 16, thumb);
    double base = SLIDER_H / 2 + font_ascent(SANS, 12) / 2 - 1;
    add_text(f, 8, base, mmss(now - t0), txt, SANS, 12);
    char r[64];
    if (state == RLP_LIVE_ENDED) std::snprintf(r, sizeof r, "of %s", mmss(hi - t0).c_str());
    else std::snprintf(r, sizeof r, "newest %s", mmss(newest - t0).c_str());
    {   char sp[40]; std::snprintf(sp, sizeof sp, "   %gx", rlp_speed()); std::strncat(r, sp, sizeof r - std::strlen(r) - 1); }
    add_text(f, ui.sx1 + 12, base, r, txt, SANS, 12);
    gl_render(f, 0, 0);
}

void draw_waiting(const Ui& ui, const char* file) {
    Frame f;
    f.w = ui.W; f.h = ui.H - ui.bar_h - SLIDER_H;
    f.bg[0] = 0.06f; f.bg[1] = 0.07f; f.bg[2] = 0.10f;
    float txt[4]; rgba(txt, 0.8f, 0.84f, 0.9f);
    add_text(f, 20, 40, "Waiting for the flight to start...", txt, SANS, 18);
    add_text(f, 20, 70, file, txt, SANS, 12);
    gl_render(f, 0, SLIDER_H);
}

bool write_ppm(const char* path, int W, int H) {
    std::vector<unsigned char> px((size_t)W * H * 4);
    glPixelStorei(GL_PACK_ALIGNMENT, 1);
    glReadBuffer(GL_BACK);
    glReadPixels(0, 0, W, H, GL_RGBA, GL_UNSIGNED_BYTE, px.data());
    FILE* o = std::fopen(path, "wb");
    if (!o) return false;
    std::fprintf(o, "P6\n%d %d\n255\n", W, H);
    for (int y = H - 1; y >= 0; y--)
        for (int x = 0; x < W; x++) std::fwrite(&px[((size_t)y * W + x) * 4], 1, 3, o);
    std::fclose(o);
    return true;
}

void do_cmd(int cmd, const char* source, const char* name) {
    rlp_cmd(cmd);
    char st[400];
    rlp_state_text(st, sizeof st);
    if (g_cmdlog) { std::fprintf(g_cmdlog, "%.3f %s %s %s\n", wall_unix(), source, name, st); std::fflush(g_cmdlog); }
}

const char* cmd_name(int c) {
    switch (c) {
        case RLP_PLAY: return "PLAY"; case RLP_GOLIVE: return "GOLIVE"; case RLP_CAMERA: return "CAMERA"; case RLP_PRIMARY: return "AIRCRAFT";
        case RLP_SECONDARY: return "TARGET"; case RLP_HUD: return "HUD"; case RLP_UNITS: return "UNITS"; case RLP_RESTART: return "RESTART";
        case RLP_PLOTS: return "PLOTS"; case RLP_PLOTSET: return "PLOTSET"; case RLP_SPEED_DOWN: return "SLOWER"; case RLP_SPEED_UP: return "FASTER";
        case RLP_HIT_PREV: return "PREVHIT"; case RLP_HIT_NEXT: return "NEXTHIT";
        case RLP_AUTOTARGET: return "AUTOTARGET"; case RLP_ZOOM_IN: return "ZOOMIN"; case RLP_ZOOM_OUT: return "ZOOMOUT";
        case RLP_FIGHT: return "ANALYSE"; case RLP_FIGHT_AGAIN: return "ANALYSE_AGAIN"; case RLP_FIGHT_CANCEL: return "ANALYSE_CANCEL";
        case RLP_FIGHT_SAVE: return "ANALYSE_SAVE"; case RLP_FIGHT_UP: return "ANALYSE_UP"; case RLP_FIGHT_DOWN: return "ANALYSE_DOWN";
        case RLP_FIGHT_PAGEUP: return "ANALYSE_PAGEUP"; case RLP_FIGHT_PAGEDOWN: return "ANALYSE_PAGEDOWN"; case RLP_FIGHT_HOME: return "ANALYSE_HOME";
        case RLP_FIGHT_END: return "ANALYSE_END"; case RLP_FIGHT_PREVLINK: return "ANALYSE_PREV"; case RLP_FIGHT_NEXTLINK: return "ANALYSE_NEXT";
        case RLP_FIGHT_GO: return "ANALYSE_GO"; case RLP_FIGHT_CLOSE: return "ANALYSE_CLOSE"; case RLP_FIGHT_SHOW: return "ANALYSE_SHOW";
        case RLP_LABELS: return "LABELS"; case RLP_DETAILS: return "DETAILS";
        case RLP_TRAILS: return "TRAILS"; case RLP_TRAILS_BACK: return "TRAILS_BACK"; default: return "?";
    }
}

struct CmdFile {
    std::string path, held;
    long long off = 0;
    void poll() {
        struct stat sb;
        if (stat(path.c_str(), &sb) != 0) return;
        if (sb.st_size < off) { off = 0; held.clear(); }
        if (sb.st_size == off) return;
        FILE* f = std::fopen(path.c_str(), "rb");
        if (!f) return;
        std::fseek(f, (long)off, SEEK_SET);
        char buf[512];
        size_t n;
        while ((n = std::fread(buf, 1, sizeof buf, f)) > 0) { held.append(buf, n); off += (long long)n; }
        std::fclose(f);
        size_t a = 0, e;
        while ((e = held.find('\n', a)) != std::string::npos) {
            std::string w = held.substr(a, e - a);
            a = e + 1;
            while (!w.empty() && (w.back() == '\r' || w.back() == ' ')) w.pop_back();
            int c = rlp_cmd_by_name(w.c_str());
            if (c >= 0) do_cmd(c, "game", w.c_str());
        }
        held.erase(0, a);
    }
};

struct Inject { double at; int kind; std::string arg; bool done = false; };

SDL_Keycode key_by_name(const std::string& a, Uint16* mod) {
    *mod = 0;
    static const struct { const char* n; SDL_Keycode k; } T[] = {{"Up", SDLK_UP}, {"Down", SDLK_DOWN}, {"PageUp", SDLK_PAGEUP}, {"PageDown", SDLK_PAGEDOWN},
        {"Home", SDLK_HOME}, {"End", SDLK_END}, {"Tab", SDLK_TAB}, {"Return", SDLK_RETURN}, {"Escape", SDLK_ESCAPE}};
    for (auto& t : T) if (a == t.n) return t.k;
    if (a.size() == 1 && a[0] >= 'A' && a[0] <= 'Z') { *mod = KMOD_LSHIFT; return (SDL_Keycode)(a[0] - 'A' + 'a'); }
    return a.empty() ? 0 : (SDL_Keycode)(unsigned char)a[0];
}

int pad_by_name(const std::string& a) {
    static const struct { const char* n; int b; } T[] = {{"A", SDL_CONTROLLER_BUTTON_A}, {"B", SDL_CONTROLLER_BUTTON_B}, {"X", SDL_CONTROLLER_BUTTON_X},
        {"Y", SDL_CONTROLLER_BUTTON_Y}, {"Back", SDL_CONTROLLER_BUTTON_BACK}, {"Up", SDL_CONTROLLER_BUTTON_DPAD_UP}, {"Down", SDL_CONTROLLER_BUTTON_DPAD_DOWN},
        {"Left", SDL_CONTROLLER_BUTTON_DPAD_LEFT}, {"Right", SDL_CONTROLLER_BUTTON_DPAD_RIGHT}, {"LB", SDL_CONTROLLER_BUTTON_LEFTSHOULDER},
        {"RB", SDL_CONTROLLER_BUTTON_RIGHTSHOULDER}};
    for (auto& t : T) if (a == t.n) return t.b;
    return -1;
}

int fight_key(SDL_Keycode k, Uint16 mod) {
    bool sh = (mod & KMOD_SHIFT) != 0;
    if (k == SDLK_n) return sh ? RLP_FIGHT_AGAIN : RLP_FIGHT;
    if (k == SDLK_x) return RLP_FIGHT_CANCEL;
    if (k == SDLK_s) return RLP_FIGHT_SAVE;
    if (!rlp_fight_open()) return -1;
    switch (k) {
        case SDLK_UP: return RLP_FIGHT_UP;           case SDLK_DOWN: return RLP_FIGHT_DOWN;
        case SDLK_PAGEUP: return RLP_FIGHT_PAGEUP;   case SDLK_PAGEDOWN: return RLP_FIGHT_PAGEDOWN;
        case SDLK_HOME: return RLP_FIGHT_HOME;       case SDLK_END: return RLP_FIGHT_END;
        case SDLK_TAB: return sh ? RLP_FIGHT_PREVLINK : RLP_FIGHT_NEXTLINK;
        case SDLK_RETURN: case SDLK_KP_ENTER: return RLP_FIGHT_GO;
        case SDLK_ESCAPE: return RLP_FIGHT_CLOSE;
        default: return -1;
    }
}

int fight_pad(int b) {
    if (b == SDL_CONTROLLER_BUTTON_BACK) return RLP_FIGHT;
    if (!rlp_fight_open()) return -1;
    int st = rlp_fight_status();
    switch (b) {
        case SDL_CONTROLLER_BUTTON_DPAD_UP: return RLP_FIGHT_UP;
        case SDL_CONTROLLER_BUTTON_DPAD_DOWN: return RLP_FIGHT_DOWN;
        case SDL_CONTROLLER_BUTTON_LEFTSHOULDER: return RLP_FIGHT_PAGEUP;
        case SDL_CONTROLLER_BUTTON_RIGHTSHOULDER: return RLP_FIGHT_PAGEDOWN;
        case SDL_CONTROLLER_BUTTON_DPAD_LEFT: return RLP_FIGHT_PREVLINK;
        case SDL_CONTROLLER_BUTTON_DPAD_RIGHT: return RLP_FIGHT_NEXTLINK;
        case SDL_CONTROLLER_BUTTON_A: return st == 4 || st == 5 ? RLP_FIGHT_AGAIN : RLP_FIGHT_GO;
        case SDL_CONTROLLER_BUTTON_B: return RLP_FIGHT_CLOSE;
        case SDL_CONTROLLER_BUTTON_X: return RLP_FIGHT_CANCEL;
        case SDL_CONTROLLER_BUTTON_Y: return RLP_FIGHT_SAVE;
        default: return -1;
    }
}

}

int main(int argc, char** argv) {
    std::string file, title = "Replay Lab - live", logpath;
    std::vector<std::pair<std::string, double>> shots;
    std::vector<bool> shots_done;
    int W = 1000, H = 640, px = SDL_WINDOWPOS_UNDEFINED, py = SDL_WINDOWPOS_UNDEFINED;
    double secs = 0, seq_at = -1;
    bool framecheck = false, maximize = false, ontop = false;
    std::string seq, cmdlogpath, inject_spec, lockshot;
    bool lockshot_done = false;
    bool analyse_at_start = false;
    int activate = -1;
    for (int i = 1; i < argc; i++) {
        std::string a = argv[i];
        auto next = [&]() -> std::string { return i + 1 < argc ? argv[++i] : ""; };
        if (a == "--size") std::sscanf(next().c_str(), "%dx%d", &W, &H);
        else if (a == "--pos") std::sscanf(next().c_str(), "%d,%d", &px, &py);
        else if (a == "--title") title = next();
        else if (a == "--max") maximize = true;
        else if (a == "--ontop") ontop = true;
        else if (a == "--log") logpath = next();
        else if (a == "--secs") secs = std::atof(next().c_str());
        else if (a == "--framecheck") framecheck = true;
        else if (a == "--cmdlog") cmdlogpath = next();
        else if (a == "--inject") inject_spec = next();
        else if (a == "--analyse") analyse_at_start = true;
        else if (a == "--activate") activate = 1;
        else if (a == "--lockshot") lockshot = next();
        else if (a == "--seq") { std::string v = next(); size_t at = v.rfind('@'); seq = v.substr(0, at); seq_at = at == std::string::npos ? 5 : std::atof(v.c_str() + at + 1); }
        else if (a == "--shot") { std::string v = next(); size_t at = v.rfind('@'); shots.push_back({v.substr(0, at), at == std::string::npos ? 5 : std::atof(v.c_str() + at + 1)}); }
        else if (a[0] != '-') file = a;
    }
    if (file.empty()) { std::fprintf(stderr, "usage: replaylab-live FILE [--size WxH] [--pos X,Y] [--max] [--ontop] [--title T] [--log F] [--secs N] [--shot F@S]\n"); return 2; }
#ifdef _WIN32
    SDL_SetHint(SDL_HINT_JOYSTICK_RAWINPUT, "0");
    SDL_SetHint(SDL_HINT_JOYSTICK_WGI, "0");
#endif
    if (SDL_Init(SDL_INIT_VIDEO | SDL_INIT_GAMECONTROLLER) != 0 && SDL_Init(SDL_INIT_VIDEO) != 0) { std::fprintf(stderr, "SDL_Init: %s\n", SDL_GetError()); return 1; }
    SDL_GL_SetAttribute(SDL_GL_DEPTH_SIZE, 24);
    SDL_GL_SetAttribute(SDL_GL_DOUBLEBUFFER, 1);
    if (activate < 0) activate = analyse_at_start ? 1 : 0;
    if (!activate) SDL_SetHint(SDL_HINT_WINDOW_NO_ACTIVATION_WHEN_SHOWN, "1");
    SDL_Window* win = SDL_CreateWindow(title.c_str(), px, py, W, H, SDL_WINDOW_OPENGL | SDL_WINDOW_RESIZABLE | (ontop ? SDL_WINDOW_ALWAYS_ON_TOP : 0));
    if (!win) { std::fprintf(stderr, "window: %s\n", SDL_GetError()); return 1; }
#ifdef _WIN32
    if (maximize && activate) SDL_MaximizeWindow(win);
#else
    if (maximize) SDL_MaximizeWindow(win);
#endif
    SDL_GLContext ctx = SDL_GL_CreateContext(win);
    if (!ctx) { std::fprintf(stderr, "context: %s\n", SDL_GetError()); return 1; }
    SDL_GL_SetSwapInterval(1);
    rlp_open_live(file.c_str());
    FILE* lg = logpath.empty() ? nullptr : std::fopen(logpath.c_str(), "w");
    if (lg) { int ax = 0, ay = 0, aw = 0, ah = 0; SDL_GetWindowPosition(win, &ax, &ay); SDL_GetWindowSize(win, &aw, &ah);
              std::fprintf(lg, "# window asked %dx%d at (%d,%d)%s%s, got %dx%d at (%d,%d) on display %d of %d\n", W, H, px, py, maximize ? " max" : "", ontop ? " ontop" : "",
                           aw, ah, ax, ay, SDL_GetWindowDisplayIndex(win), SDL_GetNumVideoDisplays()); std::fflush(lg); }
    if (!cmdlogpath.empty()) g_cmdlog = std::fopen(cmdlogpath.c_str(), "w");
    CmdFile cmdfile;
    cmdfile.path = file + ".cmd";
    {   struct stat sb;
        if (stat(cmdfile.path.c_str(), &sb) == 0) cmdfile.off = sb.st_size;   }
    std::vector<Inject> injects;
    {   size_t a = 0;
        while (a < inject_spec.size()) {
            size_t e = inject_spec.find(';', a);
            if (e == std::string::npos) e = inject_spec.size();
            std::string it = inject_spec.substr(a, e - a);
            a = e + 1;
            size_t c1 = it.find(':'), c2 = it.find(':', c1 == std::string::npos ? 0 : c1 + 1);
            if (c1 == std::string::npos || c2 == std::string::npos) continue;
            {   std::string kd = it.substr(c1 + 1, c2 - c1 - 1);
                injects.push_back({std::atof(it.substr(0, c1).c_str()), kd == "click" ? 1 : kd == "hitclick" ? 2 : kd == "hover" ? 3 : kd == "pad" ? 4
                                   : kd == "wheel" ? 5 : kd == "linkclick" ? 6 : 0, it.substr(c2 + 1)});   }
        }
    }

    Ui ui;
    bool drag = false, slide = false;
    auto t_start = std::chrono::steady_clock::now();
    double last_log = -1;
    auto t_prev = std::chrono::steady_clock::now();
    double st_poll_max = 0, st_frame_max = 0, st_frame_sum = 0;
    double chk_bar = 1, chk_pane = 1, chk_slider = 1, chk_diff = 0;
    std::vector<unsigned char> prev_px, cur_px;
    int seq_left = 0, big_dumped = 0;
    const double seq_t0 = seq_at;
    int st_frames = 0, st_updates = 0, st_hidden_frames = 0, st_noprimary_frames = 0, st_shown_min = 1 << 30, st_total = 0;
    int st_labels_min = 1 << 30, st_labels_max = 0;
    shots_done.assign(shots.size(), false);
    rl_owner::Watch owner;
    owner.init(stderr);
    for (bool run = true; run;) {
        double el = std::chrono::duration<double>(std::chrono::steady_clock::now() - t_start).count();
        if (secs > 0 && el > secs) break;
        if (owner.check(SDL_GetTicks())) { std::fprintf(stderr, "[owner] pid %ld has ended: this window closes\n", owner.pid); if (lg) std::fprintf(lg, "# owner pid %ld ended: closed\n", owner.pid); break; }
        int dw, dh;
        SDL_GL_GetDrawableSize(win, &dw, &dh);
        ui.W = dw; ui.H = dh;
        auto tp0 = std::chrono::steady_clock::now();
        int state = rlp_live_poll();
        {   double pm = std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - tp0).count();
            if (pm > st_poll_max) st_poll_max = pm;
            if (pm > 5) st_updates++; }
        if (analyse_at_start && (state != RLP_LIVE_WAITING || el > 3.0)) {
            analyse_at_start = false;
            do_cmd(RLP_FIGHT_SHOW, "start", "ANALYSE_SHOW");
        }
        rlp_fight_poll();
        layout(ui);
        cmdfile.poll();
        if (g_cmdlog) {
            char st[400];
            rlp_state_text(st, sizeof st);
            const char* t = std::strstr(st, "target=");
            const char* c = std::strstr(st, " clock=");
            std::string key = t && c && c > t ? std::string(t, c) : std::string();
            static std::string last_key;
            if (key != last_key) { last_key = key; std::fprintf(g_cmdlog, "%.3f state - %s\n", wall_unix(), st); std::fflush(g_cmdlog); }
            const char* fs = std::strstr(st, " fight=");
            std::string fkey = fs ? std::string(fs, std::strcspn(fs + 1, " ") + 1) : std::string();
            static std::string last_fkey;
            if (fkey != last_fkey) { last_fkey = fkey; std::fprintf(g_cmdlog, "%.3f fight - %s\n", wall_unix(), st); std::fflush(g_cmdlog); }
        }
        for (Inject& in : injects) {
            if (in.done || el < in.at) continue;
            in.done = true;
            SDL_Event ev;
            std::memset(&ev, 0, sizeof ev);
            if (in.kind == 2 || in.kind == 3) {
                double t0, now, lo, hi;
                int idx = std::atoi(in.arg.c_str());
                rlp_hit(idx, &t0, 0, 0, 0);
                rlp_time(&now, &lo, &hi);
                int sw, sh;
                SDL_GetWindowSize(win, &sw, &sh);
                double k = dw > 0 ? (double)sw / dw : 1;
                double x = hit_x(ui, t0, lo, hi), y = ui.H - SLIDER_H - ui.hits_h / 2.0;
                ev.type = SDL_MOUSEMOTION; ev.motion.x = (int)(x * k); ev.motion.y = (int)(y * k);
                SDL_PushEvent(&ev);
                if (in.kind == 2) {
                    ev.type = SDL_MOUSEBUTTONDOWN; ev.button.button = SDL_BUTTON_LEFT; ev.button.x = (int)(x * k); ev.button.y = (int)(y * k);
                    SDL_PushEvent(&ev);
                    ev.type = SDL_MOUSEBUTTONUP;
                    SDL_PushEvent(&ev);
                }
            } else if (in.kind == 1) {
                int sw, sh;
                SDL_GetWindowSize(win, &sw, &sh);
                double k = dw > 0 ? (double)sw / dw : 1;
                for (const Btn& b : ui.btns)
                    if (b.label.compare(0, in.arg.size(), in.arg) == 0) {
                        ev.type = SDL_MOUSEBUTTONDOWN; ev.button.button = SDL_BUTTON_LEFT;
                        ev.button.x = (int)((b.x + b.w / 2) * k); ev.button.y = (int)((b.y + b.h / 2) * k);
                        SDL_PushEvent(&ev);
                        ev.type = SDL_MOUSEBUTTONUP;
                        SDL_PushEvent(&ev);
                        break;
                    }
            } else if (in.kind == 4) {
                int b = pad_by_name(in.arg);
                if (b >= 0) { ev.type = SDL_CONTROLLERBUTTONDOWN; ev.cbutton.button = (Uint8)b; ev.cbutton.state = SDL_PRESSED; SDL_PushEvent(&ev); }
            } else if (in.kind == 5 || in.kind == 6) {
                int sw, sh;
                SDL_GetWindowSize(win, &sw, &sh);
                double k = dw > 0 ? (double)sw / dw : 1;
                double top = ui.H - SLIDER_H - ui.hits_h - ui.panel_h, x = ui.W / 2.0, y = top + ui.panel_h / 2.0;
                int lx, ly;
                if (in.kind == 6) {
                    if (!rlp_fight_link_pos(std::atoi(in.arg.c_str()), &lx, &ly)) {
                        if (g_cmdlog) { std::fprintf(g_cmdlog, "%.3f inject linkclick %s not on screen\n", wall_unix(), in.arg.c_str()); std::fflush(g_cmdlog); }
                        continue;
                    }
                    x = lx; y = top + ly;
                }
                ev.type = SDL_MOUSEMOTION; ev.motion.x = (int)(x * k); ev.motion.y = (int)(y * k);
                SDL_PushEvent(&ev);
                std::memset(&ev, 0, sizeof ev);
                if (in.kind == 5) {
                    ev.type = SDL_MOUSEWHEEL; ev.wheel.y = -std::atoi(in.arg.c_str());
                    SDL_PushEvent(&ev);
                } else {
                    ev.type = SDL_MOUSEBUTTONDOWN; ev.button.button = SDL_BUTTON_LEFT; ev.button.x = (int)(x * k); ev.button.y = (int)(y * k);
                    SDL_PushEvent(&ev);
                    ev.type = SDL_MOUSEBUTTONUP;
                    SDL_PushEvent(&ev);
                }
            } else if (!in.arg.empty()) {
                Uint16 mod;
                ev.type = SDL_KEYDOWN; ev.key.keysym.sym = key_by_name(in.arg, &mod); ev.key.keysym.mod = mod;
                SDL_PushEvent(&ev);
            }
        }
        const int pane_y = SLIDER_H + ui.hits_h + ui.panel_h, pane_h = std::max(1, ui.H - ui.bar_h - SLIDER_H - ui.hits_h - ui.panel_h);
        SDL_Event e;
        while (SDL_PollEvent(&e)) {
            if (e.type == SDL_QUIT) run = false;
            else if (e.type == SDL_KEYDOWN) {
                const SDL_Keycode ks = e.key.keysym.sym;
                int kc = -1;
                switch (ks) {
                    case SDLK_SPACE: kc = RLP_PLAY; break;     case SDLK_g: kc = RLP_GOLIVE; break;      case SDLK_c: kc = RLP_CAMERA; break;
                    case SDLK_a: kc = RLP_PRIMARY; break;      case SDLK_t: kc = RLP_SECONDARY; break;   case SDLK_h: kc = RLP_HUD; break;
                    case SDLK_u: kc = RLP_UNITS; break;        case SDLK_p: kc = RLP_PLOTS; break;       case SDLK_o: kc = RLP_PLOTSET; break;
                    case SDLK_COMMA: kc = RLP_SPEED_DOWN; break; case SDLK_PERIOD: kc = RLP_SPEED_UP; break;
                    case SDLK_PLUS: case SDLK_EQUALS: kc = RLP_ZOOM_IN; break; case SDLK_MINUS: kc = RLP_ZOOM_OUT; break;
                    case SDLK_r: kc = RLP_RESTART; break;
                    case SDLK_l: kc = RLP_LABELS; break;       case SDLK_i: kc = RLP_DETAILS; break;
                    case SDLK_w: kc = (e.key.keysym.mod & KMOD_SHIFT) ? RLP_TRAILS_BACK : RLP_TRAILS; break;
                    case SDLK_LEFTBRACKET: kc = RLP_HIT_PREV; break; case SDLK_RIGHTBRACKET: kc = RLP_HIT_NEXT; break;
                    default: break;
                }
                int fk = fight_key(ks, e.key.keysym.mod);
                if (fk >= 0) do_cmd(fk, "key", cmd_name(fk));
                else if (ks == SDLK_ESCAPE || ks == SDLK_q) run = false;
                else if (kc >= 0) do_cmd(kc, "key", cmd_name(kc));
            } else if (e.type == SDL_CONTROLLERDEVICEADDED) {
                SDL_GameControllerOpen(e.cdevice.which);
            } else if (e.type == SDL_CONTROLLERBUTTONDOWN) {
                int pc = fight_pad(e.cbutton.button);
                if (pc == RLP_FIGHT_UP || pc == RLP_FIGHT_DOWN) { rlp_cmd(pc); rlp_cmd(pc); }
                if (pc >= 0) do_cmd(pc, "pad", cmd_name(pc));
            } else if (e.type == SDL_MOUSEBUTTONDOWN && e.button.button == SDL_BUTTON_LEFT) {
                int mx = e.button.x, my = e.button.y;
                int sw, sh;
                SDL_GetWindowSize(win, &sw, &sh);
                double k = sw > 0 ? (double)dw / sw : 1;
                mx = (int)(mx * k); my = (int)(my * k);
                bool hit = false;
                for (const Btn& b : ui.btns)
                    if (mx >= b.x && mx < b.x + b.w && my >= b.y && my < b.y + b.h) { do_cmd(b.cmd, "mouse", cmd_name(b.cmd)); hit = true; break; }
                if (hit) continue;
                if (my >= ui.H - SLIDER_H) {
                    slide = true;
                } else if (in_hit_strip(ui, my)) {
                    int hb = hit_near(ui, mx);
                    if (hb >= 0) {
                        double t0;
                        rlp_hit(hb, &t0, 0, 0, 0);
                        int moved = rlp_hit_jump(hb);
                        char st[400];
                        rlp_state_text(st, sizeof st);
                        if (g_cmdlog) { std::fprintf(g_cmdlog, "%.3f mouse HITCLICK idx=%d t0=%.3f moved=%d %s\n", wall_unix(), hb, t0, moved, st); std::fflush(g_cmdlog); }
                    }
                } else if (my >= ui.bar_h && my < ui.H - SLIDER_H - ui.hits_h - ui.panel_h) drag = true;
                else if (ui.panel_h && my >= ui.H - SLIDER_H - ui.hits_h - ui.panel_h && my < ui.H - SLIDER_H - ui.hits_h) {
                    if (rlp_fight_open()) {
                        int moved = rlp_fight_click(mx, my - (ui.H - SLIDER_H - ui.hits_h - ui.panel_h));
                        if (g_cmdlog) { char st[400]; rlp_state_text(st, sizeof st); std::fprintf(g_cmdlog, "%.3f mouse LINKCLICK moved=%d %s\n", wall_unix(), moved, st); std::fflush(g_cmdlog); }
                    } else rlp_panel_click(mx, ui.W);
                }
                if (slide) {
                    double now, lo, hi;
                    rlp_time(&now, &lo, &hi);
                    double u = (mx - ui.sx0) / (ui.sx1 - ui.sx0);
                    rlp_seek(lo + std::min(1.0, std::max(0.0, u)) * (hi - lo));
                }
            } else if (e.type == SDL_MOUSEBUTTONUP && e.button.button == SDL_BUTTON_LEFT) {
                drag = slide = false;
            } else if (e.type == SDL_MOUSEMOTION) {
                int sw, sh;
                SDL_GetWindowSize(win, &sw, &sh);
                double k = sw > 0 ? (double)dw / sw : 1;
                g_mx = (int)(e.motion.x * k); g_my = (int)(e.motion.y * k);
                if (drag && (e.motion.state & SDL_BUTTON_LMASK)) rlp_drag((int)(e.motion.xrel * k), (int)(e.motion.yrel * k));
                if (slide && (e.motion.state & SDL_BUTTON_LMASK)) {
                    double now, lo, hi;
                    rlp_time(&now, &lo, &hi);
                    double u = (e.motion.x * k - ui.sx0) / (ui.sx1 - ui.sx0);
                    rlp_seek(lo + std::min(1.0, std::max(0.0, u)) * (hi - lo));
                }
            } else if (e.type == SDL_MOUSEWHEEL) {
                if (rlp_fight_open() && g_my >= ui.H - SLIDER_H - ui.hits_h - ui.panel_h && g_my < ui.H - SLIDER_H - ui.hits_h) {
                    rlp_fight_wheel(-e.wheel.y);
                    if (g_cmdlog) { char st[400]; rlp_state_text(st, sizeof st); std::fprintf(g_cmdlog, "%.3f mouse WHEEL %d %s\n", wall_unix(), -e.wheel.y, st); std::fflush(g_cmdlog); }
                } else rlp_wheel(-e.wheel.y);
            }
        }
        glViewport(0, 0, ui.W, ui.H);
        glDisable(GL_SCISSOR_TEST);
        glClearColor(0.05f, 0.06f, 0.08f, 1);
        glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
        if (state == RLP_LIVE_WAITING) draw_waiting(ui, file.c_str());
        else {
            rlp_draw(0, pane_y, ui.W, pane_h);
            if (ui.panel_h && rlp_fight_open()) rlp_draw_fight(0, SLIDER_H + ui.hits_h, ui.W, ui.panel_h);
            else if (ui.panel_h) rlp_draw_panel(0, SLIDER_H + ui.hits_h, ui.W, ui.panel_h);
        }
        draw_bar(ui, state);
        draw_slider(ui, state);
        {   int hv = in_hit_strip(ui, g_my) ? hit_near(ui, g_mx) : -1;
            if (hv != g_hover) {
                g_hover = hv;
                if (hv >= 0 && g_cmdlog) { char tx[200]; rlp_hit(hv, 0, 0, tx, sizeof tx); std::fprintf(g_cmdlog, "%.3f hover idx=%d popup=\"%s\"\n", wall_unix(), hv, tx); std::fflush(g_cmdlog); }
            } }
        draw_hits(ui);
        draw_hit_popup(ui);
        if (lg && el - last_log >= 1.0) {
            double clk, newest, t0;
            rlp_live_info(&clk, &newest, &t0);
            std::fprintf(lg, "%.3f %.3f %.3f %d %.3f swaps %d frame_ms mean %.1f max %.1f poll_ms_max %.1f rebuilds %d shown_min %d of %d primary_hidden_frames %d drawn_min%% bar %.0f pane %.0f slider %.0f max_frame_change%% %.1f labels %d..%d\n",
                         wall_unix(), clk, newest, state, rlp_live_interval(), st_frames, st_frames ? st_frame_sum / st_frames : 0.0,
                         st_frame_max, st_poll_max, st_updates, st_shown_min == (1 << 30) ? 0 : st_shown_min, st_total, st_noprimary_frames, chk_bar * 100, chk_pane * 100, chk_slider * 100, chk_diff * 100,
                         st_labels_min == (1 << 30) ? 0 : st_labels_min, st_labels_max);
            st_labels_min = 1 << 30; st_labels_max = 0;
            chk_bar = chk_pane = chk_slider = 1; chk_diff = 0;
            st_frames = st_updates = st_noprimary_frames = 0; st_shown_min = 1 << 30; st_poll_max = st_frame_max = st_frame_sum = 0;
            std::fflush(lg);
            last_log = el;
        }
        if (!lockshot.empty() && !lockshot_done) { char st[400]; rlp_state_text(st, sizeof st); if (std::strstr(st, "locks=1") || std::strstr(st, "locks=2")) { static int wait = 0; if (++wait > 20) lockshot_done = write_ppm(lockshot.c_str(), ui.W, ui.H); } }
        for (size_t k = 0; k < shots.size(); k++)
            if (!shots_done[k] && el >= shots[k].second) shots_done[k] = write_ppm(shots[k].first.c_str(), ui.W, ui.H);
        {   int sh, tot, pv;
            rlp_live_visible(&sh, &tot, &pv);
            if (state != RLP_LIVE_WAITING) { if (sh < st_shown_min) st_shown_min = sh; st_total = tot; if (!pv) st_noprimary_frames++; }
            if (state != RLP_LIVE_WAITING && lg) {
                static char ov[8192];
                rlp_overlay_text(ov, sizeof ov);
                int nl = 0;
                for (const char* q = ov; (q = std::strstr(q, "label ")) != nullptr; q += 6) if (q == ov || q[-1] == '\n') nl++;
                st_labels_min = std::min(st_labels_min, nl); st_labels_max = std::max(st_labels_max, nl);
            }
        }
        if (framecheck || seq_left > 0) {
            cur_px.resize((size_t)ui.W * ui.H * 4);
            glPixelStorei(GL_PACK_ALIGNMENT, 1);
            glReadBuffer(GL_BACK);
            glReadPixels(0, 0, ui.W, ui.H, GL_RGBA, GL_UNSIGNED_BYTE, cur_px.data());
            auto frac = [&](int y0, int y1) {
                long n = 0, d = 0;
                for (int y = y0; y < y1; y += 5)
                    for (int x = 0; x < ui.W; x += 5) {
                        const unsigned char* q = &cur_px[((size_t)y * ui.W + x) * 4];
                        n++;
                        if (!(std::abs(q[0] - 13) <= 1 && std::abs(q[1] - 15) <= 1 && std::abs(q[2] - 20) <= 1)) d++;
                    }
                return n ? (double)d / n : 1.0;
            };
            chk_slider = std::min(chk_slider, frac(0, SLIDER_H));
            chk_bar = std::min(chk_bar, frac(ui.H - ui.bar_h, ui.H));
            if (state != RLP_LIVE_WAITING) chk_pane = std::min(chk_pane, frac(pane_y, pane_y + pane_h));
            if (prev_px.size() == cur_px.size()) {
                long diff = 0, n = 0;
                for (size_t i = 0; i < cur_px.size(); i += 4 * 7) { n++; if (std::abs(cur_px[i] - prev_px[i]) + std::abs(cur_px[i + 1] - prev_px[i + 1]) > 24) diff++; }
                double fd = n ? (double)diff / n : 0.0;
                chk_diff = std::max(chk_diff, fd);
                if (fd > 0.10 && !seq.empty() && big_dumped < 3 && el >= seq_t0) {
                    for (int k = 0; k < 2; k++) {
                        char nm[1100];
                        std::snprintf(nm, sizeof nm, "%s.big%d.%d.ppm", seq.c_str(), big_dumped, k);
                        FILE* o = std::fopen(nm, "wb");
                        const std::vector<unsigned char>& im = k ? cur_px : prev_px;
                        if (o) {
                            std::fprintf(o, "P6\n%d %d\n255\n", ui.W, ui.H);
                            for (int y = ui.H - 1; y >= 0; y--)
                                for (int x = 0; x < ui.W; x++) std::fwrite(&im[((size_t)y * ui.W + x) * 4], 1, 3, o);
                            std::fclose(o);
                        }
                    }
                    big_dumped++;
                }
            }
            prev_px = cur_px;
            if (seq_left > 0) {
                char nm[1100];
                std::snprintf(nm, sizeof nm, "%s.%d.ppm", seq.c_str(), 4 - seq_left);
                FILE* o = std::fopen(nm, "wb");
                if (o) {
                    std::fprintf(o, "P6\n%d %d\n255\n", ui.W, ui.H);
                    for (int y = ui.H - 1; y >= 0; y--)
                        for (int x = 0; x < ui.W; x++) std::fwrite(&cur_px[((size_t)y * ui.W + x) * 4], 1, 3, o);
                    std::fclose(o);
                }
                seq_left--;
            }
        }
        if (!seq.empty() && seq_left == 0 && seq_at >= 0 && el >= seq_at) { seq_left = 4; seq_at = -1; }
        SDL_GL_SwapWindow(win);
        {   auto tn = std::chrono::steady_clock::now();
            double fm = std::chrono::duration<double, std::milli>(tn - t_prev).count();
            t_prev = tn; st_frames++; st_frame_sum += fm; if (fm > st_frame_max) st_frame_max = fm; }
    }
    if (lg) std::fclose(lg);
    if (g_cmdlog) std::fclose(g_cmdlog);
    rlp_close();
    SDL_GL_DeleteContext(ctx);
    SDL_DestroyWindow(win);
    SDL_Quit();
    return 0;
}

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "rl_pane.h"

#include <atomic>
#include <chrono>
#include <mutex>
#include <thread>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <memory>
#include <string>
#include <vector>

#include "analysis_panel.h"
#include "fight_panel.h"
#include "glrender.h"
#include "scene.h"

using namespace replaylab;

namespace {

const double SPEEDS[] = {0.125, 0.25, 0.5, 1, 2, 4, 8, 16, 32};
const int NSPEEDS = 9, SPEED_1X = 3, LIVE_MAX_SPEED = 7;
struct Pane {
    std::unique_ptr<Scene> sc;
    std::string name, err;
    bool playing = true, started = false;
    int speed_idx = SPEED_1X;
    std::chrono::steady_clock::time_point last;
    double lo = 0, hi = 1;
    AnalysisPanel panel;
    std::unique_ptr<struct LiveWorker> lw;
    bool live = false, follow = true, ended = false, panel_attached = false;
    int seen_restarts = 0;
    std::chrono::steady_clock::time_point last_update;
    double interval = 0.3, rate = 1.0, sc_hi = 0, t0 = 0;
    std::vector<Burst> live_bursts, hits_raw;
    unsigned hits_ver = 0;
    std::string path;
    std::unique_ptr<FightPanel> fight;
    bool plots_hidden = false;
};
Pane g;

const double TRAILS[] = {0, 2, 5, 10, 30, 60, -1, -2};
const char* const TRAIL_WORDS[] = {"off", "2", "5", "10", "30", "60", "sofar", "whole"};
const int NTRAILS = 8, TRAIL_DEFAULT = 2;
int trail_index(double v) {
    for (int i = 0; i < NTRAILS; i++) if (TRAILS[i] == v) return i;
    return TRAIL_DEFAULT;
}
bool trail_parse(const char* s, double* v) {
    std::string w(s);
    while (!w.empty() && (w.back() == '\n' || w.back() == '\r' || w.back() == ' ')) w.pop_back();
    for (int i = 0; i < NTRAILS; i++) if (w == TRAIL_WORDS[i]) { *v = TRAILS[i]; return true; }
    return false;
}
struct ViewerSettings { bool labels = false, details = false; double trail = 5.0; };
std::string settings_path() {
    const char* e = std::getenv("REPLAYLAB_SETTINGS");
    if (e && *e) return e;
    size_t s = g.path.find_last_of("/\\");
    return (s == std::string::npos ? std::string(".") : g.path.substr(0, s)) + "/replaylab-settings.txt";
}
ViewerSettings settings_load() {
    ViewerSettings v;
    if (FILE* f = std::fopen(settings_path().c_str(), "r")) {
        char line[128];
        while (std::fgets(line, sizeof line, f)) {
            if (!std::strncmp(line, "labels=", 7)) v.labels = line[7] == '1';
            else if (!std::strncmp(line, "details=", 8)) v.details = line[8] == '1';
            else if (!std::strncmp(line, "trails=", 7)) trail_parse(line + 7, &v.trail);
        }
        std::fclose(f);
    }
    if (const char* e = std::getenv("REPLAYLAB_LABELS")) v.labels = *e == '1' || !std::strcmp(e, "on");
    if (const char* e = std::getenv("REPLAYLAB_DETAILS")) v.details = *e == '1' || !std::strcmp(e, "on");
    if (const char* e = std::getenv("REPLAYLAB_TRAILS")) trail_parse(e, &v.trail);
    return v;
}
void settings_save() {
    if (!g.sc) return;
    if (FILE* f = std::fopen(settings_path().c_str(), "w")) {
        std::fprintf(f, "labels=%d\ndetails=%d\ntrails=%s\n", g.sc->opt.labels ? 1 : 0, g.sc->opt.details ? 1 : 0,
                     TRAIL_WORDS[trail_index(g.sc->opt.trail)]);
        std::fclose(f);
    }
}
void settings_apply(Scene& sc) { ViewerSettings v = settings_load(); sc.opt.labels = v.labels; sc.opt.details = v.details; sc.opt.trail = v.trail; }
std::string g_overlay_text;
const std::vector<Burst>& hit_list() { return g.live ? g.live_bursts : g.panel.bursts(); }
void fight_reset() { g.fight.reset(new FightPanel()); g.fight->set_recording(g.path); g.plots_hidden = false; }
const double LIVE_WINDOW = 30.0;
const double LIVE_END_S = 5.0;
const char* const CAMS[] = {"Cockpit", "External", "Satellite", "Free"};

int cam_index(CamMode m) { return m == CamMode::Cockpit ? 0 : m == CamMode::External ? 1 : m == CamMode::Satellite ? 2 : 3; }
CamMode cam_of(int i) { return i == 0 ? CamMode::Cockpit : i == 1 ? CamMode::External : i == 2 ? CamMode::Satellite : CamMode::Free; }

std::string short_label(std::string s) {
    size_t p = s.find(" (Player)");
    if (p != std::string::npos) s.replace(p, 9, " (you)");
    return s.size() > 22 ? s.substr(0, 21) + "." : s;
}

int cycle_track(int cur, int n, bool with_none) {
    if (n <= 0) return -1;
    int nx = cur + 1;
    if (nx >= n) nx = with_none ? -1 : 0;
    return nx;
}

}

extern "C" {

int rlp_open(const char* path) {
    g = Pane();
    g.sc.reset(new Scene());
    std::string err;
    g.sc->opt.mode = CamMode::External;
    g.sc->opt.ground_bias = true;
    if (!g.sc->load(path ? path : "", "", &err)) {
        g.err = err.empty() ? "cannot read the recording" : err;
        g.sc.reset();
        return 0;
    }
    if (g.sc->ntracks() == 0) {
        g.err = "the recording holds no aircraft";
        g.sc.reset();
        return 0;
    }
    std::string p = path;
    size_t s = p.find_last_of("/\\");
    g.name = s == std::string::npos ? p : p.substr(s + 1);
    g.path = p;
    fight_reset();
    settings_apply(*g.sc);
    g.sc->opt.primary = g.sc->primary_track();
    g.sc->set_mode(CamMode::External);
    g.sc->t_range(&g.lo, &g.hi);
    g.sc->set_clock(g.lo);
    g.panel.attach(g.sc.get());
    g.playing = true;
    g.speed_idx = SPEED_1X;
    return 1;
}

const char* rlp_error(void) { return g.err.c_str(); }
void rlp_close(void) { g = Pane(); }
void rlp_gl_reset(void) { gl_font_reset(); }

void rlp_draw(int vx, int vy, int w, int h) {
    if (!g.sc || w <= 0 || h <= 0) return;
    auto now = std::chrono::steady_clock::now();
    if (g.live && !g.ended) {
        if (!g.follow) {
            if (g.started && g.playing) {
                double dt = std::chrono::duration<double>(now - g.last).count();
                if (dt > 0.25) dt = 0.25;
                double t = g.sc->clock() + dt * SPEEDS[g.speed_idx];
                if (t >= g.sc_hi) { t = g.sc_hi; g.follow = true; g.playing = false; }
                g.sc->set_clock(t);
            }
        } else {
            g.sc->opt.events_newest = true;
            double age = std::chrono::duration<double>(now - g.last_update).count();
            double lo = g.lo, edge = g.sc_hi + age * g.rate, delay = g.interval * g.rate * 0.8 + 0.03;
            double t = std::min(g.sc_hi, std::max(lo, edge - delay));
            if (t > g.sc->clock()) g.sc->set_clock(t);
        }
    } else if (g.started && g.playing) {
        double dt = std::chrono::duration<double>(now - g.last).count();
        if (dt > 0.25) dt = 0.25;
        double t = g.sc->clock() + dt * SPEEDS[g.speed_idx];
        if (t >= g.hi) { t = g.hi; g.playing = false; }
        g.sc->set_clock(t);
    }
    g.last = now;
    g.started = true;
    Frame fr = g.sc->frame(w, h);
    g_overlay_text = g.sc->label_report();
    gl_render(fr, vx, vy);
}

static bool fight_cmd(int cmd);

void rlp_cmd(int cmd) {
    if (fight_cmd(cmd)) return;
    if (!g.sc) return;
    Scene& sc = *g.sc;
    int n = (int)sc.ntracks();
    switch (cmd) {
        case RLP_PLAY:
            if (g.live && !g.ended) {
                if (g.follow) { g.follow = false; g.playing = false; }
                else if (g.sc->clock() >= g.sc_hi - 1e-6) { g.follow = true; g.sc->set_clock(g.sc_hi); }
                else g.playing = !g.playing;
                sc.opt.events_newest = g.follow;
                break;
            }
            if (!g.playing && sc.clock() >= g.hi - 1e-6) sc.set_clock(g.lo);
            g.playing = !g.playing;
            break;
        case RLP_SPEED: g.speed_idx = (g.speed_idx + 1) % NSPEEDS; break;
        case RLP_CAMERA: sc.set_mode(cam_of((cam_index(sc.opt.mode) + 1) % 4)); break;
        case RLP_PRIMARY:
            sc.opt.primary = cycle_track(sc.primary_track(), n, false);
            sc.set_mode(sc.opt.mode);
            break;
        case RLP_SECONDARY:
            sc.opt.secondary = cycle_track(sc.secondary_track(), n, true);
            sc.opt.auto_target = false;
            sc.set_mode(sc.opt.mode);
            break;
        case RLP_HUD:
            sc.opt.primary = cycle_track(sc.primary_track(), n, false);
            sc.set_mode(CamMode::Cockpit);
            break;
        case RLP_UNITS: sc.opt.metric = !sc.opt.metric; break;
        case RLP_RESTART: if (g.live && !g.ended) break; sc.set_clock(g.lo); g.playing = true; break;
        case RLP_ANALYSIS: g.panel.cycle_mode(); break;
        case RLP_PLOTSET: g.panel.cycle_group(); break;
        case RLP_GOLIVE:
            if (g.live && !g.ended && !g.follow) { g.follow = true; g.playing = false; sc.opt.events_newest = true; sc.set_clock(g.sc_hi); }
            break;
        case RLP_SPEED_DOWN: if (g.speed_idx > 0) g.speed_idx--; break;
        case RLP_SPEED_UP: if (g.speed_idx < (g.live ? LIVE_MAX_SPEED : NSPEEDS - 1)) g.speed_idx++; break;
        case RLP_PLOTS:
            if (g.fight && g.fight->open) { g.fight->open = false; g.plots_hidden = false; g.panel.mode = AnalysisPanel::PLOTS; break; }
            g.panel.mode = g.panel.active() ? AnalysisPanel::OFF : AnalysisPanel::PLOTS;
            break;
        case RLP_AUTOTARGET: sc.opt.auto_target = !sc.opt.auto_target; sc.set_clock(sc.clock()); break;
        case RLP_HIT_PREV: case RLP_HIT_NEXT: {
            const std::vector<Burst>& hl = hit_list();
            double now = sc.clock();
            int pick = -1;
            for (int k = 0; k < (int)hl.size(); k++) {
                double t = hl[k].t0;
                if (t < g.lo - 1.0 || t > g.hi + 1.0) continue;
                if (cmd == RLP_HIT_NEXT && t > now + 0.05) { pick = k; break; }
                if (cmd == RLP_HIT_PREV && t < now - 0.05) pick = k;
            }
            if (pick >= 0) rlp_hit_jump(pick);
            break;
        }
        case RLP_ZOOM_IN: if (sc.opt.mode != CamMode::Cockpit) sc.zoom(0.8); break;
        case RLP_ZOOM_OUT: if (sc.opt.mode != CamMode::Cockpit) sc.zoom(1.25); break;
        case RLP_LABELS: sc.opt.labels = !sc.opt.labels; sc.set_clock(sc.clock()); settings_save(); break;
        case RLP_DETAILS: sc.opt.details = !sc.opt.details; sc.set_clock(sc.clock()); settings_save(); break;
        case RLP_TRAILS: case RLP_TRAILS_BACK:
            sc.opt.trail = TRAILS[(trail_index(sc.opt.trail) + (cmd == RLP_TRAILS ? 1 : NTRAILS - 1)) % NTRAILS];
            sc.set_clock(sc.clock());
            settings_save();
            break;
    }
}

void rlp_label(int cmd, char* buf, int n) {
    if (!buf || n <= 0) return;
    std::string s;
    if (g.sc) {
        Scene& sc = *g.sc;
        char t[64];
        switch (cmd) {
            case RLP_PLAY:
                if (g.live && !g.ended) s = g.follow ? "Pause" : g.playing ? "Pause" : "Play";
                else s = g.playing ? "Pause" : "Play";
                break;
            case RLP_GOLIVE: if (g.live && !g.ended && !g.follow) s = "Go live"; break;
            case RLP_SPEED_DOWN: s = "Slower"; break;
            case RLP_SPEED_UP: s = "Faster"; break;
            case RLP_PLOTS: s = g.panel.active() ? "Plots: on" : "Plots: off"; break;
            case RLP_AUTOTARGET: s = sc.opt.auto_target ? "Auto target: on" : "Auto target: off"; break;
            case RLP_SPEED:
                if (g.live && !g.ended) break;
                std::snprintf(t, sizeof t, SPEEDS[g.speed_idx] < 1 ? "Speed %.2gx" : "Speed %gx", SPEEDS[g.speed_idx]);
                s = t;
                break;
            case RLP_CAMERA: s = std::string("View: ") + (sc.opt.chase && sc.opt.mode == CamMode::External ? "Chase" : CAMS[cam_index(sc.opt.mode)]); break;
            case RLP_PRIMARY: s = "Aircraft: " + short_label(sc.track_label(sc.primary_track())); break;
            case RLP_SECONDARY: s = "Target: " + (sc.secondary_track() < 0 ? std::string("none") : short_label(sc.track_label(sc.secondary_track()))); break;
            case RLP_HUD: s = "HUD: " + short_label(sc.track_label(sc.primary_track())); break;
            case RLP_UNITS: s = sc.opt.metric ? "Units: metric" : "Units: knots, feet"; break;
            case RLP_RESTART: if (!(g.live && !g.ended)) s = "Restart"; break;
            case RLP_ANALYSIS: s = g.panel.mode_label(); break;
            case RLP_PLOTSET: s = g.panel.group_label(); break;
            case RLP_FIGHT: s = "Analysis"; break;
            case RLP_LABELS: s = sc.opt.labels ? "Labels: on" : "Labels: off"; break;
            case RLP_DETAILS: s = sc.opt.details ? "Details: on" : "Details: off"; break;
            case RLP_TRAILS: case RLP_TRAILS_BACK: {
                const bool capped = g.live && !g.ended;
                const double v = sc.opt.trail;
                if (v == 0) std::snprintf(t, sizeof t, "Trails: off");
                else if (v == -1 && capped) std::snprintf(t, sizeof t, "Trails: so far (last %g s live)", LIVE_WINDOW);
                else if (v == -1) std::snprintf(t, sizeof t, "Trails: so far");
                else if (v == -2 && capped) std::snprintf(t, sizeof t, "Trails: whole flight (last %g s live)", LIVE_WINDOW);
                else if (v == -2) std::snprintf(t, sizeof t, "Trails: whole flight");
                else if (capped && v > LIVE_WINDOW) std::snprintf(t, sizeof t, "Trails: %g s (max %g s live)", v, LIVE_WINDOW);
                else std::snprintf(t, sizeof t, "Trails: %g s", v);
                s = t;
                break;
            }
        }
    }
    std::snprintf(buf, (size_t)n, "%s", s.c_str());
}

void rlp_time(double* now, double* lo, double* hi) {
    if (now) *now = g.sc ? g.sc->clock() : 0;
    if (lo) *lo = g.lo;
    if (hi) *hi = g.hi;
}

void rlp_seek(double t) {
    if (g.live && !g.ended) { g.follow = false; g.playing = false; if (g.sc) g.sc->opt.events_newest = false; }
    if (g.sc) g.sc->set_clock(t);
}

void rlp_status(char* buf, int n) {
    if (!buf || n <= 0) return;
    if (!g.sc) { buf[0] = 0; return; }
    if (g.live && !g.ended) {
        std::snprintf(buf, (size_t)n, "%s   %s   %.1f s   %s", g.name.c_str(), g.follow ? "LIVE" : "PAUSED", g.sc->clock() - g.t0,
                      CAMS[cam_index(g.sc->opt.mode)]);
        return;
    }
    std::snprintf(buf, (size_t)n, "%s   %.1f / %.1f s   %s", g.name.c_str(), g.sc->clock() - (g.live ? g.t0 : g.lo), g.hi - (g.live ? g.t0 : g.lo),
                  CAMS[cam_index(g.sc->opt.mode)]);
}

int rlp_panel_active(void) { return g.sc && g.panel.active(); }

void rlp_draw_panel(int vx, int vy, int w, int h) {
    if (!g.sc || !g.panel.active() || w <= 0 || h <= 0) return;
    Frame fr = g.panel.frame(w, h);
    gl_render(fr, vx, vy);
}

void rlp_panel_click(int x, int w) {
    double t;
    if (g.sc && g.panel.seek_time((double)x, w, &t)) g.sc->set_clock(std::min(g.hi, std::max(g.lo, t)));
}

int rlp_hit_count(void) { return g.sc ? (int)hit_list().size() : 0; }

void rlp_hit(int i, double* t0, unsigned* rgb, char* text, int n) {
    if (!g.sc || i < 0 || i >= (int)hit_list().size()) return;
    const Burst& b = hit_list()[i];
    if (t0) *t0 = b.t0;
    if (rgb) { double c[3]; hex_rgb(b.col, c); *rgb = ((unsigned)std::lround(c[0] * 255) << 16) | ((unsigned)std::lround(c[1] * 255) << 8) | (unsigned)std::lround(c[2] * 255); }
    if (text && n > 0) std::snprintf(text, (size_t)n, "%s", b.text.c_str());
}

void rlp_hit_target(int i, unsigned* rgb, int* to_player) {
    if (!g.sc || i < 0 || i >= (int)hit_list().size()) return;
    const Burst& b = hit_list()[i];
    if (rgb) { double c[3]; hex_rgb(b.tcol, c); *rgb = ((unsigned)std::lround(c[0] * 255) << 16) | ((unsigned)std::lround(c[1] * 255) << 8) | (unsigned)std::lround(c[2] * 255); }
    if (to_player) *to_player = b.to_player ? 1 : 0;
}

int rlp_hit_jump(int i) {
    if (!g.sc || i < 0 || i >= (int)hit_list().size()) return 0;
    double t = hit_list()[i].t0;
    if (t < g.lo - 1.0 || t > g.hi + 1.0) return 0;
    rlp_seek(std::min(g.hi, std::max(g.lo, t)));
    return 1;
}

void rlp_drag(int dx, int dy) {
    if (!g.sc || (dx == 0 && dy == 0)) return;
    CamMode m = g.sc->opt.mode;
    if (m == CamMode::Cockpit) return;
    g.sc->orbit((double)dx, (double)dy);
}

void rlp_camera(double* az, double* el, double* dist) {
    if (az) *az = g.sc ? g.sc->azimuth_now() : 0;
    if (el) *el = g.sc ? g.sc->elevation_now() : 0;
    if (dist) *dist = g.sc ? g.sc->distance_now() : 0;
}

void rlp_wheel(int notches) {
    if (!g.sc || notches == 0 || g.sc->opt.mode == CamMode::Cockpit) return;
    g.sc->zoom(std::pow(0.999, -120.0 * notches));
}

}

namespace {

double secs(std::chrono::steady_clock::time_point a, std::chrono::steady_clock::time_point b) { return std::chrono::duration<double>(b - a).count(); }

}

namespace {
struct LiveWorker {
    std::thread th;
    std::atomic<bool> quit{false};
    std::mutex m;
    Scene::LiveBuildPtr ready{nullptr, &Scene::live_free};
    bool ready_full = false;
    Scene::ViewParams vp;
    std::atomic<double> newest{0};
    std::atomic<int> restarts{0};
    std::vector<Burst> hits_pub;
    unsigned hits_ver = 0;

    explicit LiveWorker(const std::string& path) { th = std::thread([this, path] { run(path); }); }
    ~LiveWorker() { quit = true; if (th.joinable()) th.join(); }

    void publish(Scene::LiveBuildPtr b, bool full) {
        std::lock_guard<std::mutex> lk(m);
        ready = std::move(b);
        ready_full = full;
    }

    void run(const std::string& path) {
        LiveReader lr(path);
        auto last_growth = std::chrono::steady_clock::now();
        double prepared_newest = -1;
        bool ended = false, built = false;
        int seen = 0;
        HitIndex hix;
        auto push_hits = [&]() {
            hix.feed(lr.rec().events);
            std::lock_guard<std::mutex> lk(m);
            hits_pub = hix.raw();
            hits_ver++;
        };
        while (!quit) {
            auto now = std::chrono::steady_clock::now();
            bool grew = lr.poll();
            if (lr.restarts != seen) {
                seen = lr.restarts;
                prepared_newest = -1; ended = false; built = false; last_growth = now;
                hix.reset();
                { std::lock_guard<std::mutex> lk(m); ready.reset(); hits_pub.clear(); hits_ver++; }
                restarts = seen;
            }
            if (grew) { last_growth = now; ended = false; push_hits(); }
            newest = lr.newest();
            if (!ended && built && secs(last_growth, now) > LIVE_END_S) {
                lr.finish();
                push_hits();
                Scene::ViewParams v;
                { std::lock_guard<std::mutex> lk(m); v = vp; }
                Scene::LiveBuildPtr b = Scene::live_prepare(lr.rec(), 0.0, v);
                publish(std::move(b), true);
                ended = true;
            } else if (!ended && lr.newest() > prepared_newest) {
                Scene::ViewParams v;
                { std::lock_guard<std::mutex> lk(m); v = vp; }
                prepared_newest = lr.newest();
                Scene::LiveBuildPtr b = Scene::live_prepare(lr.rec(), LIVE_WINDOW, v);
                if (Scene::live_has_aircraft(b.get())) { built = true; publish(std::move(b), false); }
                std::this_thread::sleep_for(std::chrono::milliseconds(20));
            } else {
                std::this_thread::sleep_for(std::chrono::milliseconds(10));
            }
        }
    }
};
}

extern "C" {

int rlp_open_live(const char* path) {
    g = Pane();
    g.live = true;
    std::string p = path ? path : "";
    size_t s = p.find_last_of("/\\");
    g.name = s == std::string::npos ? p : p.substr(s + 1);
    g.path = p;
    fight_reset();
    g.last_update = std::chrono::steady_clock::now();
    g.playing = false;
    g.lw.reset(new LiveWorker(p));
    return 1;
}

int rlp_live_state(void) { return !g.sc ? RLP_LIVE_WAITING : g.ended ? RLP_LIVE_ENDED : RLP_LIVE_LIVE; }
int rlp_live_following(void) { return g.live && g.follow; }
double rlp_live_interval(void) { return g.interval; }

void rlp_live_visible(int* shown, int* total, int* primary_shown) {
    int n = 0, tot = 0, pv = 0;
    if (g.sc) {
        tot = (int)g.sc->ntracks();
        for (int i = 0; i < tot; i++)
            if (at_clock(*g.sc->track_mut(i), g.sc->clock())) { n++; if (i == g.sc->primary_track()) pv = 1; }
    }
    if (shown) *shown = n;
    if (total) *total = tot;
    if (primary_shown) *primary_shown = pv;
}

void rlp_live_info(double* clock, double* newest, double* t0) {
    if (clock) *clock = g.sc ? g.sc->clock() : 0;
    if (newest) *newest = g.lw ? g.lw->newest.load() : 0;
    if (t0) *t0 = g.t0;
}

int rlp_live_poll(void) {
    if (!g.live || !g.lw) return RLP_LIVE_WAITING;
    LiveWorker& w = *g.lw;
    if (w.restarts != g.seen_restarts) {
        g.seen_restarts = w.restarts;
        g.sc.reset();
        g.panel = AnalysisPanel();
        fight_reset();
        g.ended = false; g.follow = true;
        g.live_bursts.clear(); g.hits_raw.clear();
    }
    auto finalize_hits = [&]() {
        g.live_bursts = g.hits_raw;
        if (g.sc) {
            const Recording* rec = g.sc->recording();
            finalize_bursts(g.live_bursts, g.sc->names(), [rec](double t) { return clock_text(*rec, t); }, &g.sc->player_ids());
        }
    };
    bool hits_new = false;
    {
        std::lock_guard<std::mutex> lk(w.m);
        if (w.hits_ver != g.hits_ver) { g.hits_raw = w.hits_pub; g.hits_ver = w.hits_ver; hits_new = true; }
    }
    if (hits_new && g.sc) finalize_hits();
    Scene::LiveBuildPtr b(nullptr, &Scene::live_free);
    bool full = false;
    {
        std::lock_guard<std::mutex> lk(w.m);
        b = std::move(w.ready);
        full = w.ready_full;
        w.ready.reset();
    }
    if (!b) return rlp_live_state();
    auto now = std::chrono::steady_clock::now();
    double prev_hi = g.sc_hi, since = secs(g.last_update, now);
    bool had = g.sc != nullptr;
    std::string err;
    if (!had) {
        std::unique_ptr<Scene> sc(new Scene());
        sc->opt.mode = CamMode::External;
        sc->opt.ground_bias = true;
        sc->opt.chase = true;
        sc->opt.auto_target = true;
        sc->opt.events_newest = true;
        settings_apply(*sc);
        if (!sc->live_start(std::move(b), "", &err)) return RLP_LIVE_WAITING;
        g.sc = std::move(sc);
        g.sc->opt.primary = g.sc->primary_track();
        g.sc->set_mode(CamMode::External);
        g.panel.attach(g.sc.get());
    } else {
        if (!g.sc->live_adopt(std::move(b), full, &err)) return rlp_live_state();
        g.panel.refresh_data(false);
    }
    finalize_hits();
    g.sc->t_range(&g.lo, &g.hi);
    static const bool s_old_edge = std::getenv("REPLAYLAB_FOLLOW_NEWEST") && std::getenv("REPLAYLAB_FOLLOW_NEWEST")[0] == '1';
    g.sc_hi = full || s_old_edge ? g.hi : g.sc->follow_edge(g.hi);
    g.t0 = g.sc->recording_t0();
    g.last_update = now;
    { std::lock_guard<std::mutex> lk(w.m); w.vp = g.sc->view_params(); }
    if (full) {
        g.ended = true;
        g.playing = false;
        g.sc->set_clock(g.hi);
    } else {
        if (g.ended) { g.ended = false; g.follow = true; }
        if (had) {
            g.interval = 0.7 * g.interval + 0.3 * std::min(2.0, since);
            if (since > 0.02 && g.sc_hi > prev_hi) g.rate = 0.7 * g.rate + 0.3 * std::min(20.0, (g.sc_hi - prev_hi) / since);
            if (g.sc->clock() < g.lo) g.sc->set_clock(g.lo);
        } else g.sc->set_clock(g.sc_hi);
    }
    return rlp_live_state();
}

}

extern "C" {

int rlp_cmd_by_name(const char* name) {
    static const struct { const char* n; int c; } T[] = {
        {"PLAY", RLP_PLAY}, {"GOLIVE", RLP_GOLIVE}, {"CAMERA", RLP_CAMERA}, {"AIRCRAFT", RLP_PRIMARY}, {"TARGET", RLP_SECONDARY},
        {"HUD", RLP_HUD}, {"UNITS", RLP_UNITS}, {"RESTART", RLP_RESTART}, {"PLOTS", RLP_PLOTS}, {"PLOTSET", RLP_PLOTSET},
        {"SLOWER", RLP_SPEED_DOWN}, {"FASTER", RLP_SPEED_UP}, {"AUTOTARGET", RLP_AUTOTARGET}, {"ZOOMIN", RLP_ZOOM_IN}, {"ZOOMOUT", RLP_ZOOM_OUT},
        {"PREVHIT", RLP_HIT_PREV}, {"NEXTHIT", RLP_HIT_NEXT}, {"LABELS", RLP_LABELS}, {"DETAILS", RLP_DETAILS},
        {"TRAILS", RLP_TRAILS}, {"TRAILS_BACK", RLP_TRAILS_BACK},
        {"ANALYSE", RLP_FIGHT}, {"ANALYSE_AGAIN", RLP_FIGHT_AGAIN}, {"ANALYSE_CANCEL", RLP_FIGHT_CANCEL}, {"ANALYSE_SAVE", RLP_FIGHT_SAVE},
        {"ANALYSE_UP", RLP_FIGHT_UP}, {"ANALYSE_DOWN", RLP_FIGHT_DOWN}, {"ANALYSE_PAGEUP", RLP_FIGHT_PAGEUP}, {"ANALYSE_PAGEDOWN", RLP_FIGHT_PAGEDOWN},
        {"ANALYSE_HOME", RLP_FIGHT_HOME}, {"ANALYSE_END", RLP_FIGHT_END}, {"ANALYSE_SHOW", RLP_FIGHT_SHOW},
        {"ANALYSE_PREV", RLP_FIGHT_PREVLINK}, {"ANALYSE_NEXT", RLP_FIGHT_NEXTLINK}, {"ANALYSE_GO", RLP_FIGHT_GO}, {"ANALYSE_CLOSE", RLP_FIGHT_CLOSE}};
    for (auto& t : T) if (name && std::strcmp(name, t.n) == 0) return t.c;
    return -1;
}

double rlp_speed(void) { return SPEEDS[g.speed_idx]; }

void rlp_overlay_text(char* buf, int n) {
    if (!buf || n <= 0) return;
    std::snprintf(buf, (size_t)n, "%s", g_overlay_text.c_str());
}

void rlp_state_text(char* buf, int n) {
    if (!buf || n <= 0) return;
    if (!g.sc) { std::snprintf(buf, (size_t)n, "no scene"); return; }
    Scene& sc = *g.sc;
    std::snprintf(buf, (size_t)n, "cam=%s%s aircraft=%d target=%d auto=%d padlock=%d locks=%d follow=%d playing=%d speed=%g plots=%d group=%d metric=%d clock=%.2f dist=%.0f hits=%d labels=%d details=%d trails=%g trail_segs=%zu",
                  CAMS[cam_index(sc.opt.mode)], sc.opt.chase && sc.opt.mode == CamMode::External ? "(chase)" : "", sc.primary_track(), sc.secondary_track(),
                  sc.opt.auto_target ? 1 : 0, sc.padlock_track(), (int)sc.locks().size(), g.follow ? 1 : 0, g.playing ? 1 : 0, SPEEDS[g.speed_idx],
                  g.panel.active() ? 1 : 0, g.panel.group, sc.opt.metric ? 1 : 0, sc.clock(), sc.distance_now(), (int)hit_list().size(),
                  sc.opt.labels ? 1 : 0, sc.opt.details ? 1 : 0, sc.opt.trail, sc.trail_segments());
    if (g.fight) {
        size_t k = std::strlen(buf);
        if (k + 1 < (size_t)n)
            std::snprintf(buf + k, (size_t)n - k, " fight=%d/%s scroll=%d sel=%d/%d", g.fight->open ? 1 : 0, g.fight->state_word(), g.fight->scroll_px(),
                          g.fight->selected_link(), g.fight->link_count());
    }
}

}

namespace {

std::string clock_mmss(double t) {
    int s = (int)std::lround(std::max(0.0, t));
    char b[32];
    std::snprintf(b, sizeof b, "%d:%02d", s / 60, s % 60);
    return b;
}

int fight_jump(double t) {
    if (!g.sc || !g.fight) return 0;
    if (t < g.lo - 1.0 || t > g.hi + 1.0) {
        g.fight->set_note(g.live && !g.ended ? "That moment is older than the live view; it can be shown after the flight." : "That moment is outside the recording.");
        return 0;
    }
    rlp_seek(std::min(g.hi, std::max(g.lo, t)));
    g.fight->set_note("Replay clock moved to " + clock_mmss(t) + ".");
    return 1;
}

void fight_show(bool on) {
    FightPanel& f = *g.fight;
    if (on == f.open) return;
    f.open = on;
    if (on) {
        if (g.panel.active()) { g.plots_hidden = true; g.panel.mode = AnalysisPanel::OFF; }
    } else if (g.plots_hidden) {
        g.plots_hidden = false;
        if (!g.panel.active()) g.panel.mode = AnalysisPanel::PLOTS;
    }
}

}

static bool fight_cmd(int cmd) {
    if ((cmd < RLP_FIGHT || cmd > RLP_FIGHT_CLOSE) && cmd != RLP_FIGHT_SHOW) return false;
    if (!g.fight) fight_reset();
    FightPanel& f = *g.fight;
    double t;
    std::string msg;
    switch (cmd) {
        case RLP_FIGHT:
            if (f.open) { fight_show(false); break; }
            fight_show(true);
            if (!f.busy() && (f.state != FightPanel::RESULT || f.stale())) f.start(false);
            break;
        case RLP_FIGHT_SHOW:
            fight_show(true);
            if (!f.busy() && (f.state != FightPanel::RESULT || f.stale())) f.start(false);
            break;
        case RLP_FIGHT_AGAIN: fight_show(true); f.start(true); break;
        case RLP_FIGHT_CANCEL: f.cancel(); break;
        case RLP_FIGHT_SAVE: f.save_text(&msg); f.set_note(msg); break;
        case RLP_FIGHT_UP: f.scroll_lines(-1); break;
        case RLP_FIGHT_DOWN: f.scroll_lines(1); break;
        case RLP_FIGHT_PAGEUP: f.scroll_pages(-1); break;
        case RLP_FIGHT_PAGEDOWN: f.scroll_pages(1); break;
        case RLP_FIGHT_HOME: f.scroll_to(false); break;
        case RLP_FIGHT_END: f.scroll_to(true); break;
        case RLP_FIGHT_PREVLINK: f.select_link(-1); break;
        case RLP_FIGHT_NEXTLINK: f.select_link(1); break;
        case RLP_FIGHT_GO: if (f.go_link(&t)) fight_jump(t); break;
        case RLP_FIGHT_CLOSE: fight_show(false); break;
    }
    return true;
}

extern "C" {

int rlp_fight_open(void) { return g.fight && g.fight->open ? 1 : 0; }

void rlp_fight_poll(void) { if (g.fight) g.fight->poll(); }

void rlp_draw_fight(int vx, int vy, int w, int h) {
    if (!g.fight || !g.fight->open || w <= 0 || h <= 0) return;
    Frame fr = g.fight->frame(w, h);
    gl_render(fr, vx, vy);
}

int rlp_fight_click(int x, int y) {
    double t;
    if (!g.fight || !g.fight->open || !g.fight->click((double)x, (double)y, &t)) return 0;
    return fight_jump(t);
}

void rlp_fight_wheel(int notches) { if (g.fight && g.fight->open) g.fight->scroll_lines(3 * notches); }

int rlp_fight_status(void) { return g.fight ? (int)g.fight->state : 0; }

int rlp_fight_link_pos(int i, int* x, int* y) {
    double fx, fy;
    if (!g.fight || !g.fight->open || !g.fight->link_pos(i, &fx, &fy)) return 0;
    if (x) *x = (int)std::lround(fx);
    if (y) *y = (int)std::lround(fy);
    return 1;
}

}

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <dirent.h>
#include <algorithm>
extern "C" int g_bob_present_kind;
#include <string>
#include <vector>
#include <strings.h>
#include <sys/stat.h>
#include <time.h>
#include "bob_playerdir.h"

#include "../replaylab/rl_pane.h"

#ifdef __APPLE__
#include <OpenGL/gl.h>
#else
#include <GL/gl.h>
#endif

extern "C" {
unsigned* bob_gdi_dc_bits(int* w, int* h);
int bob_gdi_text(int x, int y, const char* str, int pixelH, unsigned color);
int bob_gdi_text_width(const char* str, int pixelH);
void bob_gdi_present(void);
int bob_gdi_get_click(int* x, int* y);
void bob_mouse_pos(int* x, int* y, int* lbtn);
int bob_mouse_wheel(void);
extern int bob_pane_modal, bob_pane_esc;
int bob_pane_key_pop(void);
void bob_pane_key_clear(void);
int bob_pad_pane_poll(void);
unsigned long bob_msg_wait(unsigned long nCount, void* const* handles, unsigned long dwMilliseconds);
extern void (*bob_gl_overlay_cb)(int ox, int oy, int fw, int fh);
}

namespace {

struct Rect { int x, y, w, h; };
bool inside(const Rect& r, int x, int y) { return x >= r.x && y >= r.y && x < r.x + r.w && y < r.y + r.h; }

struct Btn { int cmd; Rect r; };

const int BACK = -1, PREVREC = -2, NEXTREC = -3;
const int FIGHTLINK = -97;
Btn g_btn[20];
bool g_fight_btn = true;
double g_psx = 1, g_psy = 1;
const int HITS_H = 14;
const int TXH = 15;

std::vector<std::string> g_files;
int g_cur = 0;
bool g_trace = false;

unsigned* g_fb = 0;
int g_cw = 0, g_ch = 0;
void fill(int l, int t, int r, int b, unsigned rgb) {
    if (!g_fb) return;
    if (l < 0) l = 0;
    if (t < 0) t = 0;
    if (r > g_cw) r = g_cw;
    if (b > g_ch) b = g_ch;
    for (int y = t; y < b; y++)
        for (int x = l; x < r; x++) g_fb[(size_t)y * g_cw + x] = 0xff000000u | rgb;
}
void text(int x, int y, const char* s, unsigned rgb) { bob_gdi_text(x, y, s, TXH, rgb); }
void text_centred(const Rect& r, const char* s, unsigned rgb) {
    int tw = bob_gdi_text_width(s, TXH);
    text(r.x + (r.w - tw) / 2, r.y + (r.h - TXH) / 2 - 1, s, rgb);
}

void list_recordings(const char* path) {
    g_files.clear();
    g_cur = 0;
    std::string p = path;
    size_t sl = p.find_last_of('/');
    std::string dir = sl == std::string::npos ? "." : p.substr(0, sl);
    std::vector<std::pair<time_t, std::string> > v;
    if (DIR* d = opendir(dir.c_str())) {
        while (struct dirent* e = readdir(d)) {
            size_t l = strlen(e->d_name);
            if (l < 6 || strcasecmp(e->d_name + l - 5, ".acmi") != 0) continue;
            std::string f = dir + "/" + e->d_name;
            struct stat st;
            if (stat(f.c_str(), &st) == 0 && st.st_size > 0) v.push_back(std::make_pair(st.st_mtime, f));
        }
        closedir(d);
    }
    std::sort(v.begin(), v.end(), [](const std::pair<time_t, std::string>& a, const std::pair<time_t, std::string>& b) { return a.first > b.first; });
    for (size_t i = 0; i < v.size(); i++) {
        if (v[i].second == p) g_cur = (int)i;
        g_files.push_back(v[i].second);
    }
    if (g_files.empty()) g_files.push_back(p);
}

void switch_recording(int dir) {
    int n = (int)g_files.size();
    if (n < 2) return;
    for (int k = 1; k < n; k++) {
        int i = ((g_cur + dir * k) % n + n) % n;
        rlp_close();
        if (rlp_open(g_files[i].c_str())) { g_cur = i; return; }
        fprintf(stderr, "[rlab] cannot open %s: %s\n", g_files[i].c_str(), rlp_error());
    }
    rlp_open(g_files[g_cur].c_str());
}
int g_nbtn = 0;
Rect g_pane, g_slider, g_panel, g_hits, g_full;
int g_frame = 0;
int g_vox = 0, g_voy = 0, g_vfw = 0, g_vfh = 0;

struct Shot { int frame; char path[512]; };
Shot g_shots[16];
int g_nshots = 0;

void parse_shots() {
    g_nshots = 0;
    const char* s = getenv("BOB_RLAB_SHOTS");
    while (s && *s && g_nshots < 16) {
        int f = 0, n = 0;
        if (sscanf(s, "%d:%n", &f, &n) < 1 || n == 0) break;
        s += n;
        const char* e = strchr(s, ';');
        int len = e ? (int)(e - s) : (int)strlen(s);
        if (len > 0 && len < 512) {
            g_shots[g_nshots].frame = f;
            memcpy(g_shots[g_nshots].path, s, (size_t)len);
            g_shots[g_nshots].path[len] = 0;
            g_nshots++;
        }
        s += len;
        if (*s == ';') s++;
    }
}

void write_ppm(const char* path, int w, int h) {
    unsigned char* buf = (unsigned char*)malloc((size_t)w * h * 3);
    if (!buf) return;
    glPixelStorei(GL_PACK_ALIGNMENT, 1);
    glReadPixels(0, 0, w, h, GL_RGB, GL_UNSIGNED_BYTE, buf);
    FILE* f = fopen(path, "wb");
    if (f) {
        fprintf(f, "P6\n%d %d\n255\n", w, h);
        for (int y = h - 1; y >= 0; y--) fwrite(buf + (size_t)y * w * 3, 1, (size_t)w * 3, f);
        fclose(f);
        fprintf(stderr, "[rlab] wrote %s (%dx%d)\n", path, w, h);
    }
    free(buf);
}

void overlay(int ox, int oy, int fw, int fh) {
    if (g_cw <= 0 || g_ch <= 0) return;
    g_vox = ox; g_voy = oy; g_vfw = fw; g_vfh = fh;
    double sx = (double)fw / g_cw, sy = (double)fh / g_ch;
    g_psx = sx; g_psy = sy;
    int vx = ox + (int)(g_pane.x * sx + 0.5), vw = (int)(g_pane.w * sx + 0.5);
    int vh = (int)(g_pane.h * sy + 0.5);
    int vy = oy + fh - (int)(g_pane.y * sy + 0.5) - vh;
    rlp_draw(vx, vy, vw, vh);
    if (g_panel.h > 0 && (rlp_fight_open() || rlp_panel_active())) {
        int qx = ox + (int)(g_panel.x * sx + 0.5), qw = (int)(g_panel.w * sx + 0.5), qh = (int)(g_panel.h * sy + 0.5);
        int qy = oy + fh - (int)(g_panel.y * sy + 0.5) - qh;
        if (rlp_fight_open()) rlp_draw_fight(qx, qy, qw, qh);
        else rlp_draw_panel(qx, qy, qw, qh);
    }
    int dw = ox * 2 + fw, dh = oy * 2 + fh;
    glViewport(0, 0, dw, dh);
    glColor4f(1, 1, 1, 1);
    glDisable(GL_BLEND);
    glDisable(GL_LINE_SMOOTH);
    glDisable(GL_DEPTH_TEST);
    glDisable(GL_TEXTURE_2D);
    glDisable(GL_SCISSOR_TEST);
    for (int i = 0; i < g_nshots; i++)
        if (g_shots[i].frame == g_frame) write_ppm(g_shots[i].path, dw, dh);
}

void place() {
    const int M = 8, GAP = 6, BH = 30, SH = 16, TXT = 18;
    int hits = rlp_hit_count() > 0 ? HITS_H + GAP : 0;
    int barH = TXT + 3 * BH + 2 * GAP + SH + 3 * GAP + hits;
    g_full = Rect{M, M, g_cw - 2 * M, g_ch - 2 * M - barH};
    if (rlp_panel_active() || rlp_fight_open()) {
        int h3 = g_full.h * (rlp_fight_open() ? 50 : 55) / 100;
        g_pane = Rect{g_full.x, g_full.y, g_full.w, h3};
        g_panel = Rect{g_full.x, g_full.y + h3 + GAP, g_full.w, g_full.h - h3 - GAP};
    } else {
        g_pane = g_full;
        g_panel = Rect{0, 0, 0, 0};
    }
    int y0 = g_full.y + g_full.h + GAP;
    int bw = (g_cw - 2 * M - 4 * GAP) / 5;
    g_slider = Rect{M, y0 + TXT, g_cw - 2 * M, SH};
    g_hits = Rect{M, g_slider.y + SH + 2, g_cw - 2 * M, hits ? HITS_H : 0};
    int yr1 = g_slider.y + SH + GAP + hits, yr2 = yr1 + BH + GAP, yr3 = yr2 + BH + GAP;
    static const int row1[5] = {RLP_PLAY, RLP_SPEED, RLP_CAMERA, RLP_RESTART, BACK};
    static const int row2[5] = {RLP_PRIMARY, RLP_SECONDARY, RLP_HUD, RLP_UNITS, RLP_TRAILS};
    static const int row3[7] = {RLP_ANALYSIS, RLP_PLOTSET, RLP_LABELS, RLP_DETAILS, RLP_FIGHT, PREVREC, NEXTREC};
    int n = 0;
    for (int i = 0; i < 5; i++, n++) { g_btn[n].cmd = row1[i]; g_btn[n].r = Rect{M + i * (bw + GAP), yr1, bw, BH}; }
    for (int i = 0; i < 5; i++, n++) { g_btn[n].cmd = row2[i]; g_btn[n].r = Rect{M + i * (bw + GAP), yr2, bw, BH}; }
    const int n3 = g_fight_btn ? 7 : 6;
    int bw3 = (g_cw - 2 * M - (n3 - 1) * GAP) / n3;
    for (int i = 0, k = 0; i < 7; i++) {
        if (row3[i] == RLP_FIGHT && !g_fight_btn) continue;
        g_btn[n].cmd = row3[i]; g_btn[n].r = Rect{M + k * (bw3 + GAP), yr3, bw3, BH}; n++; k++;
    }
    bool first = g_nbtn == 0;
    g_nbtn = n;
    if (first && g_trace) {
        fprintf(stderr, "[rlab] canvas %dx%d pane (%d,%d %dx%d) slider (%d,%d %dx%d)\n", g_cw, g_ch, g_pane.x, g_pane.y,
                g_pane.w, g_pane.h, g_slider.x, g_slider.y, g_slider.w, g_slider.h);
        for (int i = 0; i < g_nbtn; i++)
            fprintf(stderr, "[rlab] button cmd=%d centre (%d,%d)\n", g_btn[i].cmd, g_btn[i].r.x + g_btn[i].r.w / 2,
                    g_btn[i].r.y + g_btn[i].r.h / 2);
    }
}

int hit_near(int x) {
    int best = -1, bd = 7;
    double now, lo, hi;
    rlp_time(&now, &lo, &hi);
    for (int i = 0; i < rlp_hit_count(); i++) {
        double t0;
        rlp_hit(i, &t0, 0, 0, 0);
        if (t0 < lo || t0 > hi) continue;
        int bx = g_hits.x + 4 + (int)((g_hits.w - 8) * (hi > lo ? (t0 - lo) / (hi - lo) : 0.0));
        int d = abs(bx - x);
        if (d < bd) { bd = d; best = i; }
    }
    return best;
}

void draw_chrome(int mx, int my) {
    fill(0, 0, g_cw, g_ch, 0x141c28);
    fill(g_pane.x - 2, g_pane.y - 2, g_pane.x + g_pane.w + 2, g_pane.y + g_pane.h + 2, 0xc8b890);
    fill(g_pane.x, g_pane.y, g_pane.x + g_pane.w, g_pane.y + g_pane.h, 0x000000);
    char buf[160];
    rlp_status(buf, sizeof buf);
    text(g_pane.x, g_slider.y - 20, buf, 0xf0e8d8);
    double now, lo, hi;
    rlp_time(&now, &lo, &hi);
    double f = hi > lo ? (now - lo) / (hi - lo) : 0;
    fill(g_slider.x, g_slider.y + 5, g_slider.x + g_slider.w, g_slider.y + 11, 0x384858);
    int kx = g_slider.x + (int)(f * g_slider.w);
    fill(g_slider.x, g_slider.y + 5, kx, g_slider.y + 11, 0xe0b050);
    fill(kx - 4, g_slider.y, kx + 4, g_slider.y + g_slider.h, 0xf0f0f0);
    if (g_hits.h > 0) {
        fill(g_hits.x, g_hits.y, g_hits.x + g_hits.w, g_hits.y + g_hits.h, 0x081420);
        for (int i = 0; i < rlp_hit_count(); i++) {
            double t0;
            unsigned rgb;
            rlp_hit(i, &t0, &rgb, 0, 0);
            if (t0 < lo || t0 > hi) continue;
            int bx = g_hits.x + 4 + (int)((g_hits.w - 8) * (hi > lo ? (t0 - lo) / (hi - lo) : 0.0));
            for (int r = 0; r < 11; r++) {
                int hw = 1 + r / 3;
                fill(bx - hw - 1, g_hits.y + 1 + r, bx + hw + 2, g_hits.y + 2 + r, 0x202020);
                fill(bx - hw, g_hits.y + 1 + r, bx + hw + 1, g_hits.y + 2 + r, rgb);
            }
        }
        int hv = inside(g_hits, mx, my) ? hit_near(mx) : -1;
        if (hv >= 0) {
            char tx[200];
            rlp_hit(hv, 0, 0, tx, sizeof tx);
            int tw = bob_gdi_text_width(tx, TXH) + 8, qx = mx + 6;
            if (qx + tw > g_cw - 2) qx = g_cw - 2 - tw;
            fill(qx, g_hits.y - 22, qx + tw, g_hits.y - 4, 0xffe090);
            text(qx + 4, g_hits.y - 21, tx, 0x202020);
        }
    }
    for (int i = 0; i < g_nbtn; i++) {
        if (g_btn[i].cmd == BACK) snprintf(buf, sizeof buf, "Back");
        else if (g_btn[i].cmd == PREVREC) snprintf(buf, sizeof buf, "Prev recording %d/%d", g_cur + 1, (int)g_files.size());
        else if (g_btn[i].cmd == NEXTREC) snprintf(buf, sizeof buf, "Next recording");
        else if (g_btn[i].cmd == RLP_FIGHT) snprintf(buf, sizeof buf, "Fight analysis");
        else rlp_label(g_btn[i].cmd, buf, sizeof buf);
        const Rect& r = g_btn[i].r;
        bool hot = inside(r, mx, my);
        fill(r.x, r.y, r.x + r.w, r.y + r.h, 0x64a0c8);
        fill(r.x + 1, r.y + 1, r.x + r.w - 1, r.y + r.h - 1, hot ? 0x203850 : 0x080c10);
        text_centred(r, buf, 0xffe600);
    }
}

void seek_to(int x) {
    double now, lo, hi;
    rlp_time(&now, &lo, &hi);
    double f = (double)(x - g_slider.x) / g_slider.w;
    if (f < 0) f = 0;
    if (f > 1) f = 1;
    rlp_seek(lo + f * (hi - lo));
    if (g_trace) fprintf(stderr, "[rlab] seek x=%d -> t=%.2f of [%.2f..%.2f]\n", x, lo + f * (hi - lo), lo, hi);
}

bool press(int cmd) {
    if (g_trace) {
        char lb[160] = "";
        if (cmd >= 0) rlp_label(cmd, lb, sizeof lb);
        fprintf(stderr, "[rlab] control %d '%s' at pane frame %d\n", cmd, cmd == BACK ? "Back" : cmd == PREVREC ? "Prev" : cmd == NEXTREC ? "Next" : lb, g_frame);
    }
    if (cmd == BACK) return true;
    if (cmd == PREVREC || cmd == NEXTREC) {
        switch_recording(cmd == NEXTREC ? 1 : -1);
        if (g_trace) fprintf(stderr, "[rlab] recording %d/%d %s\n", g_cur + 1, (int)g_files.size(), g_files[g_cur].c_str());
    } else rlp_cmd(cmd);
    if (g_trace) {
        char st[200], lb[160] = "";
        double now, lo, hi;
        rlp_status(st, sizeof st);
        rlp_time(&now, &lo, &hi);
        if (cmd >= 0) rlp_label(cmd, lb, sizeof lb);
        fprintf(stderr, "[rlab]   -> label '%s' t=%.2f [%.2f..%.2f] status '%s'\n", lb, now, lo, hi, st);
    }
    return false;
}

struct Cmd { int frame; int cmd; int seek; };
Cmd g_cmds[32];
int g_ncmds = 0;
void parse_cmds() {
    g_ncmds = 0;
    const char* s = getenv("BOB_RLAB_CMDS");
    static const struct { const char* n; int c; } names[] = {
        {"play", RLP_PLAY}, {"speed", RLP_SPEED}, {"camera", RLP_CAMERA}, {"restart", RLP_RESTART}, {"analysis", RLP_ANALYSIS},
        {"plotset", RLP_PLOTSET}, {"hud", RLP_HUD}, {"primary", RLP_PRIMARY}, {"secondary", RLP_SECONDARY}, {"units", RLP_UNITS},
        {"prev", PREVREC}, {"next", NEXTREC}, {"back", BACK}, {"labels", RLP_LABELS}, {"details", RLP_DETAILS}, {"trails", RLP_TRAILS}, {"trailsback", RLP_TRAILS_BACK},
        {"fight", RLP_FIGHT}, {"fightshow", RLP_FIGHT_SHOW}, {"fightagain", RLP_FIGHT_AGAIN}, {"fightcancel", RLP_FIGHT_CANCEL},
        {"fightsave", RLP_FIGHT_SAVE}, {"fightup", RLP_FIGHT_UP}, {"fightdown", RLP_FIGHT_DOWN}, {"fightpgup", RLP_FIGHT_PAGEUP},
        {"fightpgdn", RLP_FIGHT_PAGEDOWN}, {"fightprev", RLP_FIGHT_PREVLINK}, {"fightnext", RLP_FIGHT_NEXTLINK}, {"fightgo", RLP_FIGHT_GO},
        {"fightclose", RLP_FIGHT_CLOSE}};
    while (s && *s && g_ncmds < 32) {
        int f = 0, n = 0;
        if (sscanf(s, "%d:%n", &f, &n) < 1 || n == 0) break;
        s += n;
        const char* e = strchr(s, ';');
        int len = e ? (int)(e - s) : (int)strlen(s);
        char nm[64];
        snprintf(nm, sizeof nm, "%.*s", len < 63 ? len : 63, s);
        Cmd c = {f, -99, 0};
        if (!strncmp(nm, "seek=", 5)) { c.cmd = -98; c.seek = atoi(nm + 5); }
        else if (!strncmp(nm, "fightlink=", 10)) { c.cmd = FIGHTLINK; c.seek = atoi(nm + 10); }
        else for (size_t i = 0; i < sizeof names / sizeof names[0]; i++) if (!strcmp(nm, names[i].n)) c.cmd = names[i].c;
        if (c.cmd != -99) g_cmds[g_ncmds++] = c;
        s += len;
        if (*s == ';') s++;
    }
}

void overlay_empty(int ox, int oy, int fw, int fh) {
    int dw = ox * 2 + fw, dh = oy * 2 + fh;
    glViewport(0, 0, dw, dh);
    glDisable(GL_SCISSOR_TEST);
    for (int i = 0; i < g_nshots; i++)
        if (g_shots[i].frame == g_frame) write_ppm(g_shots[i].path, dw, dh);
}
void run_empty(const char* msg) {
    g_fb = bob_gdi_dc_bits(&g_cw, &g_ch);
    unsigned* saved = 0;
    if (g_fb && g_cw > 0 && g_ch > 0) {
        saved = (unsigned*)malloc((size_t)g_cw * g_ch * 4);
        if (saved) memcpy(saved, g_fb, (size_t)g_cw * g_ch * 4);
    }
    parse_shots();
    parse_cmds();
    int autoback = getenv("BOB_RLAB_AUTOBACK") ? atoi(getenv("BOB_RLAB_AUTOBACK")) : 0;
    bob_gl_overlay_cb = overlay_empty;
    bob_pane_esc = 0;
    bob_pane_modal = 1;
    g_frame = 0;
    bool done = false;
    while (!done) {
        g_fb = bob_gdi_dc_bits(&g_cw, &g_ch);
        Rect back{g_cw / 2 - 80, g_ch / 2 + 20, 160, 30};
        bob_msg_wait(0, 0, 8);
        int x, y;
        while (bob_gdi_get_click(&x, &y)) {
            if (g_trace) fprintf(stderr, "[rlab] click (%d,%d) at pane frame %d\n", x, y, g_frame);
            if (inside(back, x, y)) { if (g_trace) fprintf(stderr, "[rlab] control Back (empty pane)\n"); done = true; }
        }
        if (bob_pane_esc) { bob_pane_esc = 0; if (g_trace) fprintf(stderr, "[rlab] Escape: leaving the empty pane\n"); done = true; }
        for (int i = 0; i < g_ncmds; i++)
            if (g_cmds[i].frame == g_frame && g_cmds[i].cmd == BACK) done = true;
        int px, py, pl;
        bob_mouse_pos(&px, &py, &pl);
        fill(0, 0, g_cw, g_ch, 0x141c28);
        int tw = bob_gdi_text_width(msg, TXH);
        text(g_cw / 2 - tw / 2, g_ch / 2 - 20, msg, 0xf0e8d8);
        fill(back.x, back.y, back.x + back.w, back.y + back.h, 0x64a0c8);
        fill(back.x + 1, back.y + 1, back.x + back.w - 1, back.y + back.h - 1, inside(back, px, py) ? 0x203850 : 0x080c10);
        text_centred(back, "Back", 0xffe600);
        g_bob_present_kind = 2;
        bob_gdi_present();
        g_frame++;
        if (autoback && g_frame >= autoback) done = true;
    }
    bob_pane_modal = 0;
    bob_gl_overlay_cb = 0;
    g_fb = bob_gdi_dc_bits(&g_cw, &g_ch);
    if (saved) {
        if (g_fb) memcpy(g_fb, saved, (size_t)g_cw * g_ch * 4);
        free(saved);
    }
    fprintf(stderr, "[rlab] empty pane closed after %d frames\n", g_frame);
}

void log_fight(const char* why) {
    if (!g_trace) return;
    char st[512];
    rlp_state_text(st, sizeof st);
    const char* f = strstr(st, " fight=");
    static std::string last;
    std::string cur = f ? f + 1 : "";
    if (cur == last && !why) return;
    last = cur;
    fprintf(stderr, "[rlab] fight %s%s%s at pane frame %d\n", cur.c_str(), why ? " after " : "", why ? why : "", g_frame);
}
void fight_click(int x, int y) {
    int px = (int)((x - g_panel.x) * g_psx + 0.5), py = (int)((y - g_panel.y) * g_psy + 0.5);
    int moved = rlp_fight_click(px, py);
    if (g_trace) fprintf(stderr, "[rlab] fight click canvas (%d,%d) panel (%d,%d) moved=%d\n", x, y, px, py, moved);
}
int fight_key(int c) {
    if (c == 'n') return RLP_FIGHT;
    if (c == 'N') return RLP_FIGHT_AGAIN;
    if (c == 'x') return RLP_FIGHT_CANCEL;
    if (c == 's') return RLP_FIGHT_SAVE;
    if (!rlp_fight_open()) return -1;
    switch (c) {
        case 1001: return RLP_FIGHT_UP;      case 1002: return RLP_FIGHT_DOWN;
        case 1003: return RLP_FIGHT_PAGEUP;  case 1004: return RLP_FIGHT_PAGEDOWN;
        case 1005: return RLP_FIGHT_HOME;    case 1006: return RLP_FIGHT_END;
        case 1007: return RLP_FIGHT_NEXTLINK; case 1008: return RLP_FIGHT_PREVLINK;
        case 1009: return RLP_FIGHT_GO;
    }
    return -1;
}
int fight_pad(int bit) {
    if (bit == 1 || !rlp_fight_open()) return -1;
    int st = rlp_fight_status();
    switch (bit) {
        case 2: return st == 4 || st == 5 ? RLP_FIGHT_AGAIN : RLP_FIGHT_GO;
        case 4: return RLP_FIGHT_CLOSE;   case 8: return RLP_FIGHT_CANCEL;   case 16: return RLP_FIGHT_SAVE;
        case 32: return RLP_FIGHT_PAGEUP; case 64: return RLP_FIGHT_PAGEDOWN;
        case 128: return RLP_FIGHT_UP;    case 256: return RLP_FIGHT_DOWN;
        case 512: return RLP_FIGHT_PREVLINK; case 1024: return RLP_FIGHT_NEXTLINK;
    }
    return -1;
}

void log_camera(const char* why) {
    if (!g_trace) return;
    double az, el, d;
    rlp_camera(&az, &el, &d);
    fprintf(stderr, "[rlab] camera after %s: az=%.2f el=%.2f dist=%.1f\n", why, az, el, d);
}

}

extern "C" {

int bob_replaylab_find(const char* campath, char* out, int n) {
    const char* force = getenv("BOB_RL_PANE_FILE");
    if (force && *force) { snprintf(out, (size_t)n, "%s", force); return 1; }
    const char* ovr = getenv("BOB_REPLAY_KEEP_DIR");
    std::string dirs[2]; int ndirs = 0;
    if (ovr && *ovr) dirs[ndirs++] = ovr;
    else { char vd[1600]; dirs[ndirs++] = bob_player_kind_dir(2, vd, sizeof vd); dirs[ndirs++] = "VIDEOS"; }
    std::string want;
    if (campath && *campath) {
        const char* b = campath;
        for (const char* p = campath; *p; p++) if (*p == '/' || *p == '\\') b = p + 1;
        want = b;
        size_t dot = want.find_last_of('.');
        if (dot != std::string::npos) want.resize(dot);
        want += ".acmi";
    }
    time_t best = 0;
    int found = 0, exact = 0;
    for (int di = 0; di < ndirs; di++) {
    const std::string& dir = dirs[di];
    DIR* d = opendir(dir.c_str());
    if (!d) continue;
    while (struct dirent* e = readdir(d)) {
        size_t l = strlen(e->d_name);
        if (l < 6 || strcasecmp(e->d_name + l - 5, ".acmi") != 0) continue;
        std::string p = dir + "/" + e->d_name;
        struct stat st;
        if (stat(p.c_str(), &st) != 0 || st.st_size <= 0) continue;
        int same = !want.empty() && strcasecmp(e->d_name, want.c_str()) == 0;
        if (exact && !same) continue;
        if (same || !found || st.st_mtime > best) {
            best = st.st_mtime;
            snprintf(out, (size_t)n, "%s", p.c_str());
            found = 1;
            exact = same;
        }
    }
    closedir(d);
    }
    return found;
}

int bob_replaylab_run(const char* acmi, void* parentWnd) {
    (void)parentWnd;
    g_trace = getenv("BOB_TRACE_RLAB") != 0;
    if (!acmi || !*acmi) {
        fprintf(stderr, "[rlab] no recordings to show\n");
        run_empty("No recordings");
        return 1;
    }
    if (!rlp_open(acmi)) {
        fprintf(stderr, "[rlab] cannot open %s: %s\n", acmi, rlp_error());
        run_empty("This recording cannot be opened");
        return 0;
    }
    fprintf(stderr, "[rlab] pane opened on %s\n", acmi);
    list_recordings(acmi);
    g_fb = bob_gdi_dc_bits(&g_cw, &g_ch);
    unsigned* saved = 0;
    if (g_fb && g_cw > 0 && g_ch > 0) {
        saved = (unsigned*)malloc((size_t)g_cw * g_ch * 4);
        if (saved) memcpy(saved, g_fb, (size_t)g_cw * g_ch * 4);
    }
    g_nbtn = 0;
    { const char* fb = getenv("BOB_RL_FIGHT_BUTTON"); g_fight_btn = !(fb && fb[0] == '0'); }
    place();
    parse_shots();
    parse_cmds();
    bob_pane_key_clear();
    int autoback = getenv("BOB_RLAB_AUTOBACK") ? atoi(getenv("BOB_RLAB_AUTOBACK")) : 0;
    bob_gl_overlay_cb = overlay;
    bob_pane_esc = 0;
    bob_pane_modal = 1;
    rlp_gl_reset();
    g_frame = 0;
    int px = 0, py = 0, pl = 0, dragging = 0, slider_drag = 0, panel_drag = 0, lastx = 0, lasty = 0;
    bool done = false;
    while (!done) {
        g_fb = bob_gdi_dc_bits(&g_cw, &g_ch);
        place();
        bob_msg_wait(0, 0, 8);
        rlp_fight_poll();
        int x, y;
        while (bob_gdi_get_click(&x, &y)) {
            if (g_trace) fprintf(stderr, "[rlab] click (%d,%d) at pane frame %d\n", x, y, g_frame);
            for (int i = 0; i < g_nbtn; i++)
                if (inside(g_btn[i].r, x, y) && press(g_btn[i].cmd)) done = true;
            bool onbtn = false;
            for (int i = 0; i < g_nbtn; i++) if (inside(g_btn[i].r, x, y)) onbtn = true;
            if (!onbtn && !inside(g_slider, x, y) && !inside(g_pane, x, y) && !inside(g_panel, x, y) && !inside(g_hits, x, y))
                if (g_trace) fprintf(stderr, "[rlab] click (%d,%d) hit nothing\n", x, y);
            if (inside(g_slider, x, y)) { seek_to(x); if (g_trace) fprintf(stderr, "[rlab] slider seek x=%d\n", x); }
            if (g_panel.h > 0 && inside(g_panel, x, y)) { if (rlp_fight_open()) fight_click(x, y); else rlp_panel_click(x - g_panel.x, g_panel.w); }
            if (g_hits.h > 0 && inside(g_hits, x, y)) {
                int hb = hit_near(x);
                if (hb >= 0) { double t0; rlp_hit(hb, &t0, 0, 0, 0); rlp_seek(t0); }
            }
        }
        if (bob_pane_esc) {
            bob_pane_esc = 0;
            if (rlp_fight_open()) { rlp_cmd(RLP_FIGHT_CLOSE); if (g_trace) fprintf(stderr, "[rlab] Escape: the fight analysis hides (frame %d)\n", g_frame); log_fight("Escape"); }
            else { if (g_trace) fprintf(stderr, "[rlab] Escape: leaving the pane at frame %d\n", g_frame); done = true; }
        }
        for (int c; (c = bob_pane_key_pop()) != 0;) {
            int fc = c == 'w' ? RLP_TRAILS : c == 'W' ? RLP_TRAILS_BACK : fight_key(c);
            if (g_trace) fprintf(stderr, "[rlab] key %d -> %d at pane frame %d\n", c, fc, g_frame);
            if (fc >= 0) { rlp_cmd(fc); log_fight("key"); }
        }
        for (int m = bob_pad_pane_poll(), bit = 1; m && bit <= 1024; bit <<= 1) {
            if (!(m & bit)) continue;
            int fc = fight_pad(bit);
            if (g_trace) fprintf(stderr, "[rlab] pad 0x%x -> %d at pane frame %d\n", bit, fc, g_frame);
            if (fc == RLP_FIGHT_UP || fc == RLP_FIGHT_DOWN) { rlp_cmd(fc); rlp_cmd(fc); }
            if (fc >= 0) { rlp_cmd(fc); log_fight("pad"); }
        }
        for (int i = 0; i < g_ncmds; i++)
            if (g_cmds[i].frame == g_frame) {
                if (g_cmds[i].cmd == FIGHTLINK) {
                    int lx = 0, ly = 0;
                    if (rlp_fight_link_pos(g_cmds[i].seek, &lx, &ly)) {
                        int cx = g_panel.x + (int)(lx / g_psx + 0.5), cy = g_panel.y + (int)(ly / g_psy + 0.5);
                        fight_click(cx, cy);
                    } else if (g_trace) fprintf(stderr, "[rlab] fight link %d is not on screen\n", g_cmds[i].seek);
                    log_fight("link click");
                } else if (g_cmds[i].cmd == -98) {
                    double now, lo, hi;
                    rlp_time(&now, &lo, &hi);
                    rlp_seek(lo + (hi - lo) * g_cmds[i].seek / 1000.0);
                    if (g_trace) fprintf(stderr, "[rlab] slider seek %d/1000 at pane frame %d\n", g_cmds[i].seek, g_frame);
                } else { if (press(g_cmds[i].cmd)) done = true; log_fight(0); }
            }
        bob_mouse_pos(&px, &py, &pl);
        if (pl) {
            if (!dragging && !slider_drag && !panel_drag) {
                if (inside(g_slider, px, py)) { slider_drag = 1; lastx = -1; }
                else if (g_panel.h > 0 && inside(g_panel, px, py)) { if (!rlp_fight_open()) { panel_drag = 1; rlp_panel_click(px - g_panel.x, g_panel.w); } else panel_drag = 2; }
                else if (inside(g_pane, px, py)) { dragging = 1; lastx = px; lasty = py; log_camera("drag start"); }
            } else if (slider_drag) { seek_to(px); if (g_trace && px != lastx) { fprintf(stderr, "[rlab] slider drag x=%d\n", px); lastx = px; } }
            else if (panel_drag == 1) rlp_panel_click(px - g_panel.x, g_panel.w);
            else if (dragging) { if (px != lastx || py != lasty) { rlp_drag(px - lastx, py - lasty); log_camera("drag"); } lastx = px; lasty = py; }
        } else dragging = slider_drag = panel_drag = 0;
        int wh = bob_mouse_wheel();
        if (wh && rlp_fight_open() && inside(g_panel, px, py)) { rlp_fight_wheel(-wh); log_fight("wheel"); }
        else if (wh && inside(g_pane, px, py)) { rlp_wheel(-wh); log_camera("wheel"); }
        log_fight(0);
        draw_chrome(px, py);
        g_bob_present_kind = 2;
        bob_gdi_present();
        g_frame++;
        if (autoback && g_frame >= autoback) done = true;
    }
    bob_pane_modal = 0;
    bob_gl_overlay_cb = 0;
    rlp_close();
    g_fb = bob_gdi_dc_bits(&g_cw, &g_ch);
    if (saved) {
        if (g_fb) memcpy(g_fb, saved, (size_t)g_cw * g_ch * 4);
        free(saved);
    }
    fprintf(stderr, "[rlab] pane closed after %d frames\n", g_frame);
    return 1;
}

}

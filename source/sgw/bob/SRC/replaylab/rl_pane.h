// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#ifdef __cplusplus
extern "C" {
#endif

enum RlpCmd {
    RLP_PLAY = 0,
    RLP_SPEED,
    RLP_CAMERA,
    RLP_PRIMARY,
    RLP_SECONDARY,
    RLP_HUD,
    RLP_UNITS,
    RLP_RESTART,
    RLP_ANALYSIS,
    RLP_PLOTSET,
    RLP_GOLIVE,
    RLP_SPEED_DOWN,
    RLP_SPEED_UP,
    RLP_PLOTS,
    RLP_AUTOTARGET,
    RLP_ZOOM_IN,
    RLP_ZOOM_OUT,
    RLP_HIT_PREV,
    RLP_HIT_NEXT,
    RLP_FIGHT,
    RLP_FIGHT_AGAIN,
    RLP_FIGHT_CANCEL,
    RLP_FIGHT_SAVE,
    RLP_FIGHT_UP, RLP_FIGHT_DOWN, RLP_FIGHT_PAGEUP, RLP_FIGHT_PAGEDOWN, RLP_FIGHT_HOME, RLP_FIGHT_END,
    RLP_FIGHT_PREVLINK, RLP_FIGHT_NEXTLINK,
    RLP_FIGHT_GO,
    RLP_FIGHT_CLOSE,
    RLP_LABELS,
    RLP_DETAILS,
    RLP_FIGHT_SHOW,
    RLP_TRAILS,
    RLP_TRAILS_BACK,
    RLP_NCMD
};

int rlp_open(const char* acmi_path);
const char* rlp_error(void);
void rlp_close(void);

void rlp_draw(int vx, int vy, int w, int h);
void rlp_gl_reset(void);

void rlp_cmd(int cmd);
void rlp_label(int cmd, char* buf, int n);
void rlp_time(double* now, double* lo, double* hi);
void rlp_seek(double t);
void rlp_status(char* buf, int n);

void rlp_drag(int dx, int dy);
void rlp_camera(double* az, double* el, double* dist);
void rlp_wheel(int notches);

int rlp_panel_active(void);
void rlp_draw_panel(int vx, int vy, int w, int h);
void rlp_panel_click(int x, int w);
int rlp_hit_count(void);
void rlp_hit(int i, double* t0, unsigned* rgb, char* text, int n);
void rlp_hit_target(int i, unsigned* rgb, int* to_player);
int rlp_hit_jump(int i);

int rlp_fight_open(void);
void rlp_fight_poll(void);
void rlp_draw_fight(int vx, int vy, int w, int h);
int rlp_fight_click(int x, int y);
void rlp_fight_wheel(int notches);
int rlp_fight_status(void);
int rlp_fight_link_pos(int i, int* x, int* y);

enum { RLP_LIVE_WAITING = 0, RLP_LIVE_LIVE = 1, RLP_LIVE_ENDED = 2 };
int rlp_open_live(const char* acmi_path);
int rlp_live_poll(void);
int rlp_live_state(void);
int rlp_live_following(void);
void rlp_live_info(double* clock, double* newest, double* t0);
void rlp_live_visible(int* shown, int* total, int* primary_shown);
int rlp_cmd_by_name(const char* name);
void rlp_state_text(char* buf, int n);
void rlp_overlay_text(char* buf, int n);
double rlp_speed(void);
double rlp_live_interval(void);

#ifdef __cplusplus
}
#endif

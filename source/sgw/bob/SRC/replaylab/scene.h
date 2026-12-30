// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#include <cmath>
#include <map>
#include <set>
#include <memory>
#include <string>
#include <vector>

#include "acmi.h"
#include "font.h"
#include "geom.h"
#include "identity.h"
#include "mesh.h"
#include "terrain.h"
#include "track.h"

namespace replaylab {

enum class CamMode { Cockpit, External, Satellite, Free };

struct Item {
    std::shared_ptr<Geom> g;
    M4 model;
    bool lines = false;
    float width = 1.0f;
    bool smooth = false;
    bool blend = false;
    int depth = 0;
    int actor = -1;
    bool bias = false;
};

struct Prim {
    enum Kind { Rect, Line, Ellipse, Poly, Text, Clip, Strip } kind = Rect;
    double x = 0, y = 0, w = 0, h = 0;
    float fill[4] = {0, 0, 0, 0}, stroke[4] = {0, 0, 0, 0};
    float sw = 0;
    std::vector<double> pts;
    std::string text;
    Face face = SANS;
    double px = 12;
    double rot = 0;
    bool dash = false;
    bool on = false;
};

struct Frame {
    std::vector<Item> items;
    std::vector<Prim> overlay;
    float bg[3] = {0, 0, 0};
    M4 proj, view;
    int w = 0, h = 0;
};

struct Rounds;

struct SceneOptions {
    CamMode mode = CamMode::External;
    bool frame_fight = true;
    double vex = 0;
    double trail = 5.0;
    double size_mult = 10.0;
    int dogfight = 0;
    bool shots = true, lift = true, lift_all = false, head = false, course = false, los = false;
    double glyph_frac = 0.06;
    int primary = -1, secondary = -1;
    double distance = 0;
    bool overlay = true;
    bool ground_bias = false;
    bool metric = false;
    bool chase = false;
    bool auto_target = false;
    bool events_newest = false;
    bool labels = true;
    bool details = false;
};

class Scene {
public:
    Scene();
    ~Scene();
    bool load(const std::string& path, const std::string& hmap, std::string* err);
    struct LiveBuild;
    static void live_free(LiveBuild* p);
    static bool live_has_aircraft(const LiveBuild* p);
    typedef std::unique_ptr<LiveBuild, void (*)(LiveBuild*)> LiveBuildPtr;
    struct ViewParams { double cx = 0, cy = 0, floor = 0, zx = 1; };
    static LiveBuildPtr live_prepare(const Recording& full, double window, const ViewParams& vp);
    ViewParams view_params() const;
    bool live_start(LiveBuildPtr b, const std::string& hmap, std::string* err);
    bool live_adopt(LiveBuildPtr b, bool full_refresh, std::string* err);
    double recording_t0() const { return t0_; }
    SceneOptions opt;
    void refresh();
    void set_mode(CamMode m);
    void set_clock(double t);
    double clock() const { return clock_; }
    double azimuth_now() const { return opt.chase && opt.mode == CamMode::External ? chase_daz_ : az_; }
    double elevation_now() const { return opt.chase && opt.mode == CamMode::External ? chase_del_ : el_; }
    double distance_now() const { return dist_; }
    void t_range(double* lo, double* hi) const;
    Frame frame(int w, int h);
    size_t ntracks() const { return tracks_.size(); }
    int find_track(const std::string& key) const;
    std::string track_label(int i) const { return i >= 0 && i < (int)tracks_.size() ? tracks_[i].id.display : std::string(); }
    int primary_track() const { return primary_idx(); }
    double follow_edge(double hi) const;
    int details_track() const;
    std::string label_report() const;
    size_t trail_segments() const { return trail_segs_; }
    const Recording* recording() const { return rec_.get(); }
    Track* track_mut(int i) { return i >= 0 && i < (int)tracks_.size() ? tracks_[i].tr.get() : nullptr; }
    const std::string& track_colour(int i) const { return tracks_[i].colour; }
    const std::vector<Event>& sim_events() const { return sim_events_; }
    const std::map<std::string, std::pair<std::string, std::string>>& names() const { return names_; }
    const std::set<std::string>& player_ids() const { return players_; }
    int secondary_track() const { return secondary_idx(); }
    const std::vector<std::pair<int, int>>& locks() const { return locks_; }
    int padlock_track() const { return pad_idx_; }
    std::string describe() const;
    void orbit(double daz, double del);
    void zoom(double factor);
    void dog_mouse(double dyaw, double dpitch, double dfac);

private:
    size_t trail_segs_ = 0;
    struct TrackInfo {
        std::unique_ptr<Track> tr;
        Identity id;
        std::string kind, colour;
        const Shape* shape = nullptr;
        Array T;
        std::vector<V3> P, R;
        std::vector<char> join;
        std::vector<int> seg;
        std::vector<uint32_t> chain;
    };
    struct Placed { V3 p, up, fwd, vel; double len2; bool here = false; };
    std::unique_ptr<Recording> rec_;
    double t0_ = 0;
    std::vector<TrackInfo> tracks_;
    std::vector<std::unique_ptr<Rounds>> rounds_;
    std::unique_ptr<HeightGrid> terrain_;
    std::vector<Event> sim_events_;
    std::set<std::string> players_;
    std::map<std::string, std::pair<std::string, std::string>> names_;
    std::string ref_date_, ref_clock_;
    bool has_ref_dt_ = false;
    long long ref_epoch_ = 0;
    double clock_ = 0;
    bool have_origin_ = false;
    double cx_ = 0, cy_ = 0, floor_ = 0, zx_ = 1, ext_ = 1, glyph_ = 1, height_ = 1;
    double box_[4] = {0, 0, 0, 0};
    bool fit_pending_ = false;
    std::shared_ptr<Geom> sky_, ground_, tmesh_, grid_;
    bool gold_ = true;
    V3 centre_;
    double dist_ = 1000, el_ = 25, az_ = -60, fov_ = 60.0;
    V3 eye_, cfwd_, cup_;
    double cockpit_fov_ = 90.0;
    double dog_off_[3] = {0, 0, 1};
    bool dog_active_ = false;
    V3 backdrop_c_;
    std::map<int, Placed> placed_;
    std::vector<std::pair<V3, V3>> lift_lines_;
    struct Lbl { V3 p, g; std::string l1, l2, col; };
    std::vector<Lbl> labels_;
    bool has_rel_ = false;
    V3 rel_a_, rel_b_;
    std::string rel_text_;
    std::vector<std::pair<std::string, std::string>> banners_;
    std::string date_txt_, clock_txt_;
    std::vector<std::string> details_;
    std::string details_col_;
    std::vector<Item> dyn_;
    struct ActorPl { std::string kind, colour; V3 p, fwd, right, up; double L; const Shape* shape; };
    std::vector<ActorPl> actors_;
    struct Tag { V3 p; std::string text, col; };
    std::vector<Tag> tags_;
    struct Ctl { double t; int kind; std::string a, b; };
    std::vector<Ctl> ctl_;
    size_t ctl_seen_ = (size_t)-1;
    std::vector<std::pair<int, int>> locks_;
    int pad_idx_ = -1;
    double chase_az_ = 0, chase_t_ = 0, chase_daz_ = 0, chase_del_ = 0;
    bool chase_init_ = false;
    void update_ctl();
    void update_locks(std::vector<Item>& out);

    bool at_clk(const Track& t, double c) const { return at_clock(t, c); }
    V3 scene_pos(const Track& t, double c) const;
    int primary_idx() const;
    int secondary_idx() const;
    void init_camera();
    void build_tracks();
    void build_trails();
    static void trails_for(TrackInfo& ti, const ViewParams& vp);
    void install(LiveBuild& b);
    void update();
    void camera_update();
    void follow();
    void orbit_to(const V3& cam, const V3& target);
    void dogfight(int mode, const V3& p, const V3& fwd, const V3& s);
    void place_marker(int k, double t, std::vector<Item>& out);
    void update_shots(std::vector<Item>& out);
    void update_lift(std::vector<Item>& out);
    void overlay_state();
    V3 eye_pos() const;
    M4 view_matrix() const;
    M4 proj_matrix(int w, int h) const;
    bool project(const V3& P, int w, int h, double out[3]) const;
    struct Hud {
        bool valid = false, metric = false;
        double yaw = 0, pitch = 0, roll = 0, fpa = NAN, course = 0, spd = NAN, alt = 0, aoa = NAN, mach = NAN, g = NAN;
        std::string spd_label;
    } hud_;
    void hud_state(int k, double t);
    void paint_hud(Frame& f) const;
    void tape(Frame& f, double x, double cy, double th, bool has, double val, int minor, int major, double pxu, bool right,
              Face fc, double fpx, double spx, const std::string& label) const;
    void build_overlay(Frame& f, bool full) const;
    std::string colour_of(int k) const;
};

void hex_rgb(const std::string& hex, double rgb[3]);
std::string hex_lighter(const std::string& hex, int factor);

}
